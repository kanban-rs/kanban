use super::*;
use crate::{CardWindow, CardWindowKey, CardWindowPage, CardWindowPageData};

impl Model {
    /// The load state of the card window identified by `key`: the loaded prefix
    /// of that window's filtered, board-sorted live-card list, or `NotLoaded`.
    pub fn card_window_state(&self, key: &CardWindowKey) -> LoadState<&CardWindow> {
        self.card_windows
            .get(key)
            .map(|state| state.as_ref())
            .unwrap_or(LoadState::NotLoaded)
    }

    /// Drop every window for `board_id` whose key does not satisfy `keep`,
    /// together with the index entries of their cards. Called when a filter or
    /// search changes so stale windows are not served.
    pub fn retain_card_windows(&mut self, board_id: Uuid, keep: impl Fn(&CardWindowKey) -> bool) {
        let removed: HashSet<CardWindowKey> = self
            .card_windows
            .keys()
            .filter(|key| key.board_id == board_id && !keep(key))
            .cloned()
            .collect();
        if removed.is_empty() {
            return;
        }
        for keys in self.window_card_index.values_mut() {
            keys.retain(|window_key| !removed.contains(window_key));
        }
        self.window_card_index.retain(|_id, keys| !keys.is_empty());
        for key in removed {
            self.card_windows.remove(&key);
        }
    }

    /// Fold one page of a window into the stored prefix, in order: page 1
    /// replaces the window, a later page appends only if it lines up with the
    /// loaded prefix. `pub(crate)` because only `apply_resolved` drives it.
    pub(crate) fn apply_card_window_page(
        &mut self,
        page: CardWindowPage,
        state: LoadState<CardWindowPageData>,
    ) {
        let CardWindowPage {
            key,
            page: page_num,
            page_size,
        } = page;
        match state {
            LoadState::Loaded(data) => {
                let CardWindowPageData { cards, total } = data;
                match page_num {
                    1 => {
                        let replaced: Vec<Uuid> = self
                            .card_windows
                            .get(&key)
                            .and_then(|state| state.loaded())
                            .map(|window| window.cards.iter().map(|card| card.id).collect())
                            .unwrap_or_default();
                        self.card_windows.insert(
                            key.clone(),
                            LoadState::Loaded(CardWindow {
                                cards,
                                total,
                                page_size,
                            }),
                        );
                        let kept: HashSet<Uuid> = self
                            .card_windows
                            .get(&key)
                            .and_then(|state| state.loaded())
                            .map(|window| window.cards.iter().map(|card| card.id).collect())
                            .unwrap_or_default();
                        for id in replaced {
                            if !kept.contains(&id) {
                                self.unindex_window_card(&id, &key);
                            }
                        }
                        self.index_window_cards(&key);
                    }
                    number if number > 1 => {
                        self.append_window_page(&key, number, page_size, cards, total);
                    }
                    _ => {}
                }
                self.maybe_promote_window(&key);
            }
            LoadState::Failed(error) => {
                if page_num == 1 {
                    self.card_windows.insert(key, LoadState::Failed(error));
                }
            }
            LoadState::Missing | LoadState::NotLoaded => {}
        }
    }

    fn index_window_cards(&mut self, key: &CardWindowKey) {
        if let Some(LoadState::Loaded(window)) = self.card_windows.get(key) {
            for card in &window.cards {
                let keys = self.window_card_index.entry(card.id).or_default();
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
        }
    }

    fn index_window_card(&mut self, card_id: &Uuid, key: &CardWindowKey) {
        let keys = self.window_card_index.entry(*card_id).or_default();
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }

    fn unindex_window_card(&mut self, card_id: &Uuid, key: &CardWindowKey) {
        if let Some(keys) = self.window_card_index.get_mut(card_id) {
            keys.retain(|window_key| window_key != key);
            if keys.is_empty() {
                self.window_card_index.remove(card_id);
            }
        }
    }

    fn append_window_page(
        &mut self,
        key: &CardWindowKey,
        page_num: u32,
        page_size: u32,
        cards: Vec<Card>,
        total: usize,
    ) {
        let expected_start = (page_num as usize - 1) * page_size as usize;
        let loaded_ids: Option<HashSet<Uuid>> = self
            .card_windows
            .get(key)
            .and_then(|state| state.loaded())
            .filter(|window| window.page_size == page_size && window.cards.len() >= expected_start)
            .map(|window| window.cards.iter().map(|card| card.id).collect());
        let Some(loaded_ids) = loaded_ids else {
            return;
        };
        let appended: Vec<Card> = cards
            .into_iter()
            .filter(|card| !loaded_ids.contains(&card.id))
            .collect();
        for card in &appended {
            self.index_window_card(&card.id, key);
        }
        if let Some(LoadState::Loaded(window)) = self.card_windows.get_mut(key) {
            window.total = total;
            window.cards.extend(appended);
        }
    }

    fn maybe_promote_window(&mut self, key: &CardWindowKey) {
        let Some(column_id) = key.column_id else {
            return;
        };
        if !key.is_unfiltered() {
            return;
        }
        let complete_cards = match self.card_windows.get(key) {
            Some(LoadState::Loaded(window)) if window.is_complete() => Some(window.cards.clone()),
            _ => None,
        };
        let Some(mut cards) = complete_cards else {
            return;
        };
        if matches!(
            self.cards_by_column.get(&column_id),
            Some(LoadState::Loaded(_))
        ) {
            return;
        }
        cards.sort_by_key(|card| card.position);
        self.set_cards_of_column(column_id, LoadState::Loaded(cards));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashSet};

    fn card(board: Uuid, col: Uuid, title: &str, pos: i32) -> Card {
        Card::new(board, col, title, pos)
    }

    fn page(key: &CardWindowKey, page: u32, page_size: u32) -> CardWindowPage {
        CardWindowPage {
            key: key.clone(),
            page,
            page_size,
        }
    }

    fn ids(cards: &[Card]) -> Vec<Uuid> {
        cards.iter().map(|c| c.id).collect()
    }

    fn seed_window(
        model: &mut Model,
        key: &CardWindowKey,
        cards: Vec<Card>,
        total: usize,
        page_size: u32,
    ) {
        model.card_windows.insert(
            key.clone(),
            LoadState::Loaded(CardWindow {
                cards: cards.clone(),
                total,
                page_size,
            }),
        );
        for c in &cards {
            model
                .window_card_index
                .entry(c.id)
                .or_default()
                .push(key.clone());
        }
    }

    #[test]
    fn test_a_first_window_page_becomes_a_loaded_window_with_its_total() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let cards = vec![
            card(board, col, "a", 0),
            card(board, col, "b", 1),
            card(board, col, "c", 2),
        ];
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 3),
            LoadState::Loaded(CardWindowPageData { cards, total: 10 }),
        );
        match model.card_window_state(&key) {
            LoadState::Loaded(w) => {
                assert_eq!(w.cards.len(), 3);
                assert_eq!(w.total, 10);
                assert_eq!(w.page_size, 3);
            }
            other => panic!("expected a loaded window, got {other:?}"),
        }
    }

    #[test]
    fn test_an_aligned_second_page_appends() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let c = card(board, col, "c", 2);
        let d = card(board, col, "d", 3);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 2),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone(), b.clone()],
                total: 4,
            }),
        );
        model.apply_card_window_page(
            page(&key, 2, 2),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![c.clone(), d.clone()],
                total: 4,
            }),
        );
        match model.card_window_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), vec![a.id, b.id, c.id, d.id]),
            other => panic!("expected a loaded window, got {other:?}"),
        }
    }

    #[test]
    fn test_a_page_starting_beyond_the_prefix_is_ignored() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let c = card(board, col, "c", 2);
        let expected = vec![a.id, b.id, c.id];
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 3),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone(), b.clone(), c.clone()],
                total: 20,
            }),
        );
        model.apply_card_window_page(
            page(&key, 3, 3),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![card(board, col, "x", 6)],
                total: 20,
            }),
        );
        match model.card_window_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), expected),
            other => panic!("expected a loaded window, got {other:?}"),
        }
    }

    #[test]
    fn test_a_failed_first_page_marks_the_window_failed() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Failed(Arc::new(KanbanError::unsupported("boom"))),
        );
        assert!(model.card_window_state(&key).is_failed());
    }

    #[test]
    fn test_a_page_overlapping_a_patched_prefix_appends_only_new_rows() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let rows: Vec<Card> = (0..9)
            .map(|i| card(board, col, &format!("row-{i}"), i))
            .collect();
        let mut model = Model::default();
        seed_window(&mut model, &key, rows.clone(), 10, 5);
        let page2 = vec![
            rows[5].clone(),
            rows[6].clone(),
            rows[7].clone(),
            rows[8].clone(),
            card(board, col, "row-9", 9),
        ];
        model.apply_card_window_page(
            page(&key, 2, 5),
            LoadState::Loaded(CardWindowPageData {
                cards: page2,
                total: 10,
            }),
        );
        match model.card_window_state(&key) {
            LoadState::Loaded(w) => {
                assert_eq!(w.cards.len(), 10);
                let mut seen = HashSet::new();
                for c in &w.cards {
                    assert!(seen.insert(c.id), "duplicate card id in window");
                }
            }
            other => panic!("expected a loaded window, got {other:?}"),
        }
    }

    #[test]
    fn test_a_failed_growth_page_keeps_the_loaded_prefix() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let expected = vec![a.id, b.id];
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 2),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone(), b.clone()],
                total: 10,
            }),
        );
        model.apply_card_window_page(
            page(&key, 2, 2),
            LoadState::Failed(Arc::new(KanbanError::unsupported("boom"))),
        );
        match model.card_window_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), expected),
            other => panic!("expected the loaded prefix to survive, got {other:?}"),
        }
    }

    #[test]
    fn test_a_complete_unfiltered_column_window_fills_the_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let first = card(board, col, "first", 0);
        let second = card(board, col, "second", 1);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![second.clone(), first.clone()],
                total: 2,
            }),
        );
        assert!(model.card_window_state(&key).is_loaded());
        match model.column_cards_state(col) {
            LoadState::Loaded(c) => assert_eq!(ids(c), vec![first.id, second.id]),
            other => panic!("expected the column tier filled by promotion, got {other:?}"),
        }
    }

    #[test]
    fn test_a_filtered_complete_window_does_not_fill_the_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::new(board, Some(col), BTreeSet::new(), true, None);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![card(board, col, "a", 0), card(board, col, "b", 1)],
                total: 2,
            }),
        );
        assert!(model.card_window_state(&key).is_loaded());
        assert!(model.column_cards_state(col).is_not_loaded());
    }

    #[test]
    fn test_a_board_wide_window_never_fills_a_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, None);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![card(board, col, "a", 0), card(board, col, "b", 1)],
                total: 2,
            }),
        );
        assert!(model.card_window_state(&key).is_loaded());
        assert!(model.column_cards_state(col).is_not_loaded());
    }

    #[test]
    fn test_card_by_id_state_finds_a_card_only_present_in_a_window() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::new(board, Some(col), BTreeSet::new(), true, None);
        let c = card(board, col, "windowed", 0);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![c.clone()],
                total: 1,
            }),
        );
        assert!(model.card_by_id_state(c.id).is_loaded());
    }

    #[test]
    fn test_retain_card_windows_drops_rejected_keys_and_their_index_entries() {
        let board = Uuid::new_v4();
        let col_a = Uuid::new_v4();
        let col_b = Uuid::new_v4();
        let keep_key = CardWindowKey::new(board, Some(col_a), BTreeSet::new(), true, None);
        let drop_key = CardWindowKey::new(board, Some(col_b), BTreeSet::new(), true, None);
        let ca = card(board, col_a, "a", 0);
        let cb = card(board, col_b, "b", 0);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&keep_key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![ca.clone()],
                total: 1,
            }),
        );
        model.apply_card_window_page(
            page(&drop_key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![cb.clone()],
                total: 1,
            }),
        );
        model.retain_card_windows(board, |k| *k == keep_key);
        assert!(model.card_window_state(&keep_key).is_loaded());
        assert!(model.card_window_state(&drop_key).is_not_loaded());
        assert!(model.card_by_id_state(ca.id).is_loaded());
        assert!(model.card_by_id_state(cb.id).is_not_loaded());
    }

    #[test]
    fn test_replacing_a_window_prunes_its_index_entries_for_dropped_cards() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardWindowKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone(), b.clone()],
                total: 2,
            }),
        );
        model.apply_card_window_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone()],
                total: 1,
            }),
        );
        let names = |model: &Model, id: Uuid| {
            model
                .window_card_index
                .get(&id)
                .map(|keys| keys.contains(&key))
                .unwrap_or(false)
        };
        assert!(
            names(&model, a.id),
            "a card still in the window must stay indexed under its key"
        );
        assert!(
            !names(&model, b.id),
            "a card dropped by a page-1 replacement must not stay indexed under the replaced key"
        );
    }

    #[test]
    fn test_a_card_held_by_two_windows_stays_findable_when_one_window_is_retained() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let col_key = CardWindowKey::new(board, Some(col), BTreeSet::new(), true, None);
        let board_key = CardWindowKey::unfiltered(board, None);
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let mut model = Model::default();
        model.apply_card_window_page(
            page(&col_key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone()],
                total: 1,
            }),
        );
        model.apply_card_window_page(
            page(&board_key, 1, 10),
            LoadState::Loaded(CardWindowPageData {
                cards: vec![a.clone(), b.clone()],
                total: 2,
            }),
        );
        model.retain_card_windows(board, |k| *k == col_key);
        assert!(
            model.card_by_id_state(a.id).is_loaded(),
            "a card still held by the retained window must stay findable after the other window is dropped"
        );
        assert!(
            model.card_by_id_state(b.id).is_not_loaded(),
            "a card only held by the dropped window must not stay findable"
        );
    }

    #[test]
    fn test_card_window_key_normalises_an_empty_search_to_none() {
        let board = Uuid::new_v4();
        let empty = CardWindowKey::new(board, None, BTreeSet::new(), false, Some(""));
        assert!(empty.search.is_none());
        let query = CardWindowKey::new(board, None, BTreeSet::new(), false, Some("query"));
        assert_eq!(query.search.as_deref(), Some("query"));
    }

    #[test]
    fn test_card_window_key_to_filter_maps_every_field_and_leaves_sort_to_the_board() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let sprint = Uuid::new_v4();
        let mut sprints = BTreeSet::new();
        sprints.insert(sprint);
        let expected_sprints: HashSet<Uuid> = sprints.iter().copied().collect();
        let key = CardWindowKey::new(board, Some(col), sprints, true, Some("query"));
        let filter = key.to_filter();
        assert_eq!(filter.board_id, Some(board));
        assert_eq!(filter.column_id, Some(col));
        assert_eq!(filter.sprint_ids, Some(expected_sprints));
        assert!(filter.hide_assigned);
        assert_eq!(filter.search.as_deref(), Some("query"));
        assert!(filter.sort.is_none());
    }
}

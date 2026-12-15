use super::*;
use crate::{CardListing, CardListingKey, CardListingPage, CardListingPageData};

impl Model {
    /// The load state of the card listing identified by `key`: the loaded prefix
    /// of that listing's filtered, board-sorted live-card list, or `NotLoaded`.
    pub fn card_listing_state(&self, key: &CardListingKey) -> LoadState<&CardListing> {
        self.card_listings
            .get(key)
            .map(|state| state.as_ref())
            .unwrap_or(LoadState::NotLoaded)
    }

    /// Drop every listing for `board_id` whose key does not satisfy `keep`,
    /// together with the index entries of their cards. Called when a filter or
    /// search changes so stale listings are not served.
    pub fn retain_card_listings(&mut self, board_id: Uuid, keep: impl Fn(&CardListingKey) -> bool) {
        let removed: HashSet<CardListingKey> = self
            .card_listings
            .keys()
            .filter(|key| key.board_id == board_id && !keep(key))
            .cloned()
            .collect();
        if removed.is_empty() {
            return;
        }
        for keys in self.listing_card_index.values_mut() {
            keys.retain(|listing_key| !removed.contains(listing_key));
        }
        self.listing_card_index.retain(|_id, keys| !keys.is_empty());
        for key in removed {
            self.card_listings.remove(&key);
        }
    }

    /// Fold one page of a listing into the stored prefix, in order: page 1
    /// replaces the listing, a later page appends only if it lines up with the
    /// loaded prefix. `pub(crate)` because only `apply_resolved` drives it.
    pub(crate) fn apply_card_listing_page(
        &mut self,
        page: CardListingPage,
        state: LoadState<CardListingPageData>,
    ) {
        let CardListingPage {
            key,
            page: page_num,
            page_size,
        } = page;
        match state {
            LoadState::Loaded(data) => {
                let CardListingPageData { cards, total } = data;
                match page_num {
                    1 => {
                        let replaced: Vec<Uuid> = self
                            .card_listings
                            .get(&key)
                            .and_then(|state| state.loaded())
                            .map(|listing| listing.cards.iter().map(|card| card.id).collect())
                            .unwrap_or_default();
                        self.card_listings.insert(
                            key.clone(),
                            LoadState::Loaded(CardListing {
                                cards,
                                total,
                                page_size,
                            }),
                        );
                        let kept: HashSet<Uuid> = self
                            .card_listings
                            .get(&key)
                            .and_then(|state| state.loaded())
                            .map(|listing| listing.cards.iter().map(|card| card.id).collect())
                            .unwrap_or_default();
                        for id in replaced {
                            if !kept.contains(&id) {
                                self.unindex_listing_card(&id, &key);
                            }
                        }
                        self.index_listing_cards(&key);
                    }
                    number if number > 1 => {
                        self.append_listing_page(&key, number, page_size, cards, total);
                    }
                    _ => {}
                }
                self.maybe_promote_listing(&key);
            }
            LoadState::Failed(error) => {
                if page_num == 1 {
                    self.card_listings.insert(key, LoadState::Failed(error));
                }
            }
            LoadState::Missing | LoadState::NotLoaded => {}
        }
    }

    fn index_listing_cards(&mut self, key: &CardListingKey) {
        if let Some(LoadState::Loaded(listing)) = self.card_listings.get(key) {
            for card in &listing.cards {
                let keys = self.listing_card_index.entry(card.id).or_default();
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
        }
    }

    fn index_listing_card(&mut self, card_id: &Uuid, key: &CardListingKey) {
        let keys = self.listing_card_index.entry(*card_id).or_default();
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }

    fn unindex_listing_card(&mut self, card_id: &Uuid, key: &CardListingKey) {
        if let Some(keys) = self.listing_card_index.get_mut(card_id) {
            keys.retain(|listing_key| listing_key != key);
            if keys.is_empty() {
                self.listing_card_index.remove(card_id);
            }
        }
    }

    fn append_listing_page(
        &mut self,
        key: &CardListingKey,
        page_num: u32,
        page_size: u32,
        cards: Vec<Card>,
        total: usize,
    ) {
        let expected_start = (page_num as usize - 1) * page_size as usize;
        let loaded_ids: Option<HashSet<Uuid>> = self
            .card_listings
            .get(key)
            .and_then(|state| state.loaded())
            .filter(|listing| {
                listing.page_size == page_size && listing.cards.len() >= expected_start
            })
            .map(|listing| listing.cards.iter().map(|card| card.id).collect());
        let Some(loaded_ids) = loaded_ids else {
            return;
        };
        let appended: Vec<Card> = cards
            .into_iter()
            .filter(|card| !loaded_ids.contains(&card.id))
            .collect();
        for card in &appended {
            self.index_listing_card(&card.id, key);
        }
        if let Some(LoadState::Loaded(listing)) = self.card_listings.get_mut(key) {
            listing.total = total;
            listing.cards.extend(appended);
        }
    }

    fn maybe_promote_listing(&mut self, key: &CardListingKey) {
        let Some(column_id) = key.column_id else {
            return;
        };
        if !key.is_unfiltered() {
            return;
        }
        let complete_cards = match self.card_listings.get(key) {
            Some(LoadState::Loaded(listing)) if listing.is_complete() => {
                Some(listing.cards.clone())
            }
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

    fn page(key: &CardListingKey, page: u32, page_size: u32) -> CardListingPage {
        CardListingPage {
            key: key.clone(),
            page,
            page_size,
        }
    }

    fn ids(cards: &[Card]) -> Vec<Uuid> {
        cards.iter().map(|c| c.id).collect()
    }

    fn seed_listing(
        model: &mut Model,
        key: &CardListingKey,
        cards: Vec<Card>,
        total: usize,
        page_size: u32,
    ) {
        model.card_listings.insert(
            key.clone(),
            LoadState::Loaded(CardListing {
                cards: cards.clone(),
                total,
                page_size,
            }),
        );
        for c in &cards {
            model
                .listing_card_index
                .entry(c.id)
                .or_default()
                .push(key.clone());
        }
    }

    #[test]
    fn test_a_first_listing_page_becomes_a_loaded_listing_with_its_total() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let cards = vec![
            card(board, col, "a", 0),
            card(board, col, "b", 1),
            card(board, col, "c", 2),
        ];
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 3),
            LoadState::Loaded(CardListingPageData { cards, total: 10 }),
        );
        match model.card_listing_state(&key) {
            LoadState::Loaded(w) => {
                assert_eq!(w.cards.len(), 3);
                assert_eq!(w.total, 10);
                assert_eq!(w.page_size, 3);
            }
            other => panic!("expected a loaded listing, got {other:?}"),
        }
    }

    #[test]
    fn test_an_aligned_second_page_appends() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let c = card(board, col, "c", 2);
        let d = card(board, col, "d", 3);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 2),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone(), b.clone()],
                total: 4,
            }),
        );
        model.apply_card_listing_page(
            page(&key, 2, 2),
            LoadState::Loaded(CardListingPageData {
                cards: vec![c.clone(), d.clone()],
                total: 4,
            }),
        );
        match model.card_listing_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), vec![a.id, b.id, c.id, d.id]),
            other => panic!("expected a loaded listing, got {other:?}"),
        }
    }

    #[test]
    fn test_a_page_starting_beyond_the_prefix_is_ignored() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let c = card(board, col, "c", 2);
        let expected = vec![a.id, b.id, c.id];
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 3),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone(), b.clone(), c.clone()],
                total: 20,
            }),
        );
        model.apply_card_listing_page(
            page(&key, 3, 3),
            LoadState::Loaded(CardListingPageData {
                cards: vec![card(board, col, "x", 6)],
                total: 20,
            }),
        );
        match model.card_listing_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), expected),
            other => panic!("expected a loaded listing, got {other:?}"),
        }
    }

    #[test]
    fn test_a_failed_first_page_marks_the_listing_failed() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Failed(Arc::new(KanbanError::unsupported("boom"))),
        );
        assert!(model.card_listing_state(&key).is_failed());
    }

    #[test]
    fn test_a_page_overlapping_a_patched_prefix_appends_only_new_rows() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let rows: Vec<Card> = (0..9)
            .map(|i| card(board, col, &format!("row-{i}"), i))
            .collect();
        let mut model = Model::default();
        seed_listing(&mut model, &key, rows.clone(), 10, 5);
        let page2 = vec![
            rows[5].clone(),
            rows[6].clone(),
            rows[7].clone(),
            rows[8].clone(),
            card(board, col, "row-9", 9),
        ];
        model.apply_card_listing_page(
            page(&key, 2, 5),
            LoadState::Loaded(CardListingPageData {
                cards: page2,
                total: 10,
            }),
        );
        match model.card_listing_state(&key) {
            LoadState::Loaded(w) => {
                assert_eq!(w.cards.len(), 10);
                let mut seen = HashSet::new();
                for c in &w.cards {
                    assert!(seen.insert(c.id), "duplicate card id in listing");
                }
            }
            other => panic!("expected a loaded listing, got {other:?}"),
        }
    }

    #[test]
    fn test_a_failed_growth_page_keeps_the_loaded_prefix() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let expected = vec![a.id, b.id];
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 2),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone(), b.clone()],
                total: 10,
            }),
        );
        model.apply_card_listing_page(
            page(&key, 2, 2),
            LoadState::Failed(Arc::new(KanbanError::unsupported("boom"))),
        );
        match model.card_listing_state(&key) {
            LoadState::Loaded(w) => assert_eq!(ids(&w.cards), expected),
            other => panic!("expected the loaded prefix to survive, got {other:?}"),
        }
    }

    #[test]
    fn test_a_complete_unfiltered_column_listing_fills_the_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let first = card(board, col, "first", 0);
        let second = card(board, col, "second", 1);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![second.clone(), first.clone()],
                total: 2,
            }),
        );
        assert!(model.card_listing_state(&key).is_loaded());
        match model.column_cards_state(col) {
            LoadState::Loaded(c) => assert_eq!(ids(c), vec![first.id, second.id]),
            other => panic!("expected the column tier filled by promotion, got {other:?}"),
        }
    }

    #[test]
    fn test_a_filtered_complete_listing_does_not_fill_the_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::new(board, Some(col), BTreeSet::new(), true, None);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![card(board, col, "a", 0), card(board, col, "b", 1)],
                total: 2,
            }),
        );
        assert!(model.card_listing_state(&key).is_loaded());
        assert!(model.column_cards_state(col).is_not_loaded());
    }

    #[test]
    fn test_a_board_wide_listing_never_fills_a_column_tier() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, None);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![card(board, col, "a", 0), card(board, col, "b", 1)],
                total: 2,
            }),
        );
        assert!(model.card_listing_state(&key).is_loaded());
        assert!(model.column_cards_state(col).is_not_loaded());
    }

    #[test]
    fn test_card_by_id_state_finds_a_card_only_present_in_a_listing() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::new(board, Some(col), BTreeSet::new(), true, None);
        let c = card(board, col, "listinged", 0);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![c.clone()],
                total: 1,
            }),
        );
        assert!(model.card_by_id_state(c.id).is_loaded());
    }

    #[test]
    fn test_retain_card_listings_drops_rejected_keys_and_their_index_entries() {
        let board = Uuid::new_v4();
        let col_a = Uuid::new_v4();
        let col_b = Uuid::new_v4();
        let keep_key = CardListingKey::new(board, Some(col_a), BTreeSet::new(), true, None);
        let drop_key = CardListingKey::new(board, Some(col_b), BTreeSet::new(), true, None);
        let ca = card(board, col_a, "a", 0);
        let cb = card(board, col_b, "b", 0);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&keep_key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![ca.clone()],
                total: 1,
            }),
        );
        model.apply_card_listing_page(
            page(&drop_key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![cb.clone()],
                total: 1,
            }),
        );
        model.retain_card_listings(board, |k| *k == keep_key);
        assert!(model.card_listing_state(&keep_key).is_loaded());
        assert!(model.card_listing_state(&drop_key).is_not_loaded());
        assert!(model.card_by_id_state(ca.id).is_loaded());
        assert!(model.card_by_id_state(cb.id).is_not_loaded());
    }

    #[test]
    fn test_replacing_a_listing_prunes_its_index_entries_for_dropped_cards() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let key = CardListingKey::unfiltered(board, Some(col));
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone(), b.clone()],
                total: 2,
            }),
        );
        model.apply_card_listing_page(
            page(&key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone()],
                total: 1,
            }),
        );
        let names = |model: &Model, id: Uuid| {
            model
                .listing_card_index
                .get(&id)
                .map(|keys| keys.contains(&key))
                .unwrap_or(false)
        };
        assert!(
            names(&model, a.id),
            "a card still in the listing must stay indexed under its key"
        );
        assert!(
            !names(&model, b.id),
            "a card dropped by a page-1 replacement must not stay indexed under the replaced key"
        );
    }

    #[test]
    fn test_a_card_held_by_two_listings_stays_findable_when_one_listing_is_retained() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let col_key = CardListingKey::new(board, Some(col), BTreeSet::new(), true, None);
        let board_key = CardListingKey::unfiltered(board, None);
        let a = card(board, col, "a", 0);
        let b = card(board, col, "b", 1);
        let mut model = Model::default();
        model.apply_card_listing_page(
            page(&col_key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone()],
                total: 1,
            }),
        );
        model.apply_card_listing_page(
            page(&board_key, 1, 10),
            LoadState::Loaded(CardListingPageData {
                cards: vec![a.clone(), b.clone()],
                total: 2,
            }),
        );
        model.retain_card_listings(board, |k| *k == col_key);
        assert!(
            model.card_by_id_state(a.id).is_loaded(),
            "a card still held by the retained listing must stay findable after the other listing is dropped"
        );
        assert!(
            model.card_by_id_state(b.id).is_not_loaded(),
            "a card only held by the dropped listing must not stay findable"
        );
    }

    #[test]
    fn test_card_listing_key_normalises_an_empty_search_to_none() {
        let board = Uuid::new_v4();
        let empty = CardListingKey::new(board, None, BTreeSet::new(), false, Some(""));
        assert!(empty.search.is_none());
        let query = CardListingKey::new(board, None, BTreeSet::new(), false, Some("query"));
        assert_eq!(query.search.as_deref(), Some("query"));
    }

    #[test]
    fn test_card_listing_key_to_filter_maps_every_field_and_leaves_sort_to_the_board() {
        let board = Uuid::new_v4();
        let col = Uuid::new_v4();
        let sprint = Uuid::new_v4();
        let mut sprints = BTreeSet::new();
        sprints.insert(sprint);
        let expected_sprints: HashSet<Uuid> = sprints.iter().copied().collect();
        let key = CardListingKey::new(board, Some(col), sprints, true, Some("query"));
        let filter = key.to_filter();
        assert_eq!(filter.board_id, Some(board));
        assert_eq!(filter.column_id, Some(col));
        assert_eq!(filter.sprint_ids, Some(expected_sprints));
        assert!(filter.hide_assigned);
        assert_eq!(filter.search.as_deref(), Some("query"));
        assert!(filter.sort.is_none());
    }
}

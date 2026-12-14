use std::collections::BTreeSet;

use crate::{Card, CardListFilter};
use uuid::Uuid;

/// One server-ordered, filtered list of a board's live cards. Sorted by the
/// board's own sort, so the sort is not part of the key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardListingKey {
    pub board_id: Uuid,
    /// `None` is the whole board (the flat view).
    pub column_id: Option<Uuid>,
    pub sprint_ids: BTreeSet<Uuid>,
    pub hide_assigned: bool,
    /// Never `Some("")`: `new` normalises an empty query to `None`.
    pub search: Option<String>,
}

impl CardListingKey {
    pub fn new(
        board_id: Uuid,
        column_id: Option<Uuid>,
        sprint_ids: BTreeSet<Uuid>,
        hide_assigned: bool,
        search: Option<&str>,
    ) -> Self {
        Self {
            board_id,
            column_id,
            sprint_ids,
            hide_assigned,
            search: search.map(|s| s.to_string()).filter(|s| !s.is_empty()),
        }
    }

    pub fn unfiltered(board_id: Uuid, column_id: Option<Uuid>) -> Self {
        Self {
            board_id,
            column_id,
            sprint_ids: BTreeSet::new(),
            hide_assigned: false,
            search: None,
        }
    }

    pub fn is_unfiltered(&self) -> bool {
        self.sprint_ids.is_empty() && !self.hide_assigned && self.search.is_none()
    }

    /// The `CardListFilter` this key selects; `sort` stays `None` so the
    /// board's own sort applies.
    pub fn to_filter(&self) -> CardListFilter {
        CardListFilter {
            board_id: Some(self.board_id),
            column_id: self.column_id,
            sprint_ids: if self.sprint_ids.is_empty() {
                None
            } else {
                Some(self.sprint_ids.iter().copied().collect())
            },
            hide_assigned: self.hide_assigned,
            search: self.search.clone(),
            sort: None,
            ..Default::default()
        }
    }
}

/// One page of a listing: rows `(page - 1) * page_size .. page * page_size`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardListingPage {
    pub key: CardListingKey,
    pub page: u32,
    pub page_size: u32,
}

/// What reading one page returned.
#[derive(Debug, Clone)]
pub struct CardListingPageData {
    pub cards: Vec<Card>,
    pub total: usize,
}

/// The loaded prefix of a listing.
#[derive(Debug, Clone)]
pub struct CardListing {
    pub cards: Vec<Card>,
    pub total: usize,
    pub page_size: u32,
}

impl CardListing {
    pub fn is_complete(&self) -> bool {
        self.cards.len() >= self.total
    }
}

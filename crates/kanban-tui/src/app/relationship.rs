use kanban_domain::Model;
use kanban_view::ListComponent;
use std::collections::HashSet;
use uuid::Uuid;

pub fn relationship_cards_matching_search(
    model: &Model,
    card_ids: &[Uuid],
    search: &str,
) -> Vec<Uuid> {
    if search.is_empty() {
        return card_ids.to_vec();
    }
    let search_lower = search.to_lowercase();
    card_ids
        .iter()
        .filter(|card_id| {
            model
                .card_by_id_state(**card_id)
                .loaded()
                .copied()
                .map(|c| c.title.to_lowercase().contains(&search_lower))
                .unwrap_or(false)
        })
        .copied()
        .collect()
}

pub struct RelationshipState {
    pub card_ids: Vec<Uuid>,
    pub selected: HashSet<Uuid>,
    pub popup_list: ListComponent,
    pub search: String,
    pub search_active: bool,
    pub parents_list: ListComponent,
    pub children_list: ListComponent,
}

impl RelationshipState {
    pub fn open_popup_list(&mut self, candidate_count: usize) {
        self.popup_list.reset();
        self.popup_list.update_item_count(candidate_count);
    }
}

impl Default for RelationshipState {
    fn default() -> Self {
        Self {
            card_ids: Vec::new(),
            selected: HashSet::new(),
            popup_list: ListComponent::new(false),
            search: String::new(),
            search_active: false,
            parents_list: ListComponent::new(false),
            children_list: ListComponent::new(false),
        }
    }
}

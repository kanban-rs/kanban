use kanban_view::ListComponent;
use std::collections::HashSet;
use uuid::Uuid;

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

use crate::app::{
    App, AppMode, BoardField, BoardFocus, CardField, CardFocus, DialogMode, LabelAction, LabelRow,
    SprintTaskPanel,
};
use crate::dialog::handle_dialog_input;
use crate::editor::edit_in_external_editor;
use crate::events::EventHandler;
use crossterm::event::KeyCode;
use kanban_core::Editable;
use kanban_domain::card_lifecycle::sorted_board_columns;
use kanban_domain::{
    BoardSettingsDto, CardMetadataDto, Column, DependencyGraph, FieldSearcher, KanbanOperations,
    Label, LoadState, MutationOperations, Searcher,
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

// Viewport constants (must match ui.rs values)
const RELATIONSHIP_VIEWPORT_RAW: usize = 5;

#[derive(Clone, Copy)]
pub(crate) enum RelationSide {
    Parents,
    Children,
}

impl App {
    /// The columns a user actually sees on the board detail Columns panel:
    /// board-scoped, position-ordered, and narrowed by `filter.column_search`
    /// when it holds a query (an inactive/empty search matches everything,
    /// per `FieldSearcher`'s empty-query contract). This is the single
    /// source of truth for both rendering (`ui::board_detail`) and index
    /// resolution in the column handlers, so a filtered list and an
    /// unfiltered handler can never disagree on what index N means. Prefers
    /// the board-scoped column tier and falls back to the flat one, per
    /// `board_columns_view`.
    pub(crate) fn visible_board_columns(&self, board_id: uuid::Uuid) -> LoadState<Vec<Column>> {
        self.board_columns_view(board_id).map(|columns| {
            let ordered = sorted_board_columns(board_id, &columns);
            let query = self.filter.column_search.active_query().unwrap_or("");
            let searcher = FieldSearcher::new(query, |c: &&Column| c.name.as_str());
            kanban_view::list_query::search_and_sort(
                ordered,
                |c| searcher.matches(c),
                |a, b| a.position.cmp(&b.position),
            )
            .into_iter()
            .cloned()
            .collect()
        })
    }

    fn column_count_for_board(&self, board_id: uuid::Uuid) -> usize {
        self.visible_board_columns(board_id).loaded_or_empty().len()
    }

    fn enter_column_focus(&mut self, board_id: uuid::Uuid, select_last: bool) {
        if !self.visible_board_columns(board_id).is_loaded() {
            self.set_error("Columns are not loaded yet");
            return;
        }
        let column_count = self.column_count_for_board(board_id);
        self.dialog_input
            .column_list
            .update_item_count(column_count);
        let selected = if column_count == 0 {
            None
        } else if select_last {
            Some(column_count - 1)
        } else {
            Some(0)
        };
        self.dialog_input.column_list.set_selected_index(selected);
    }

    pub fn handle_card_detail_key(
        &mut self,
        key_code: KeyCode,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        let mut should_restart = false;
        match key_code {
            KeyCode::Esc => {
                self.pop_mode();
                self.selection.active_card_id = None;
                self.focus.card_focus = CardFocus::Title;
                self.relationship.parents_list.selection.clear();
                self.relationship.children_list.selection.clear();
                self.selection.card_navigation_history.clear();
            }
            KeyCode::Char('1') => {
                self.focus.card_focus = CardFocus::Title;
            }
            KeyCode::Char('2') => {
                self.focus.card_focus = CardFocus::Metadata;
            }
            KeyCode::Char('3') => {
                self.focus.card_focus = CardFocus::Description;
            }
            KeyCode::Char('4') => {
                self.focus.card_focus = CardFocus::Parents;
            }
            KeyCode::Char('5') => {
                self.focus.card_focus = CardFocus::Children;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                match self.focus.card_focus {
                    CardFocus::Parents => {
                        // Navigate within parents list or wrap to next section
                        let (Some(parents), Some(children)) = (
                            self.get_current_card_parents(),
                            self.get_current_card_children(),
                        ) else {
                            self.set_error(
                                "Relationships are still loading. Try again in a moment.",
                            );
                            return should_restart;
                        };
                        if !parents.is_empty() {
                            let was_at_boundary = self.relationship.parents_list.navigate_down();
                            let viewport = self
                                .relationship
                                .parents_list
                                .get_adjusted_viewport_height(RELATIONSHIP_VIEWPORT_RAW);
                            self.relationship
                                .parents_list
                                .ensure_selected_visible(viewport);

                            if was_at_boundary {
                                // At last parent, wrap to Children section
                                self.focus.card_focus = CardFocus::Children;
                                self.relationship.parents_list.selection.clear();

                                self.relationship
                                    .children_list
                                    .update_item_count(children.len());
                                if !children.is_empty() {
                                    self.relationship.children_list.selection.jump_to_first();
                                }
                            }
                        } else {
                            // No parents, move to Children section
                            self.focus.card_focus = CardFocus::Children;
                        }
                    }
                    CardFocus::Children => {
                        // Navigate within children list or wrap to next section
                        let Some(children) = self.get_current_card_children() else {
                            self.set_error(
                                "Relationships are still loading. Try again in a moment.",
                            );
                            return should_restart;
                        };
                        if !children.is_empty() {
                            let was_at_boundary = self.relationship.children_list.navigate_down();
                            let viewport = self
                                .relationship
                                .children_list
                                .get_adjusted_viewport_height(RELATIONSHIP_VIEWPORT_RAW);
                            self.relationship
                                .children_list
                                .ensure_selected_visible(viewport);

                            if was_at_boundary {
                                // At last child, wrap to Title section
                                self.focus.card_focus = CardFocus::Title;
                                self.relationship.children_list.selection.clear();
                            }
                        } else {
                            // No children, move to Title section
                            self.focus.card_focus = CardFocus::Title;
                        }
                    }
                    _ => {
                        // Navigate between sections
                        self.focus.card_focus = match self.focus.card_focus {
                            CardFocus::Title => CardFocus::Metadata,
                            CardFocus::Metadata => CardFocus::Description,
                            CardFocus::Description => CardFocus::Parents,
                            CardFocus::Parents => CardFocus::Children,
                            CardFocus::Children => CardFocus::Title,
                        };
                    }
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                match self.focus.card_focus {
                    CardFocus::Parents => {
                        // Navigate within parents list or wrap to previous section
                        let Some(parents) = self.get_current_card_parents() else {
                            self.set_error(
                                "Relationships are still loading. Try again in a moment.",
                            );
                            return should_restart;
                        };
                        if !parents.is_empty() {
                            let was_at_boundary = self.relationship.parents_list.navigate_up();
                            let viewport = self
                                .relationship
                                .parents_list
                                .get_adjusted_viewport_height(RELATIONSHIP_VIEWPORT_RAW);
                            self.relationship
                                .parents_list
                                .ensure_selected_visible(viewport);

                            if was_at_boundary {
                                // At first parent or no selection, wrap to Description section
                                self.focus.card_focus = CardFocus::Description;
                                self.relationship.parents_list.selection.clear();
                            }
                        } else {
                            // No parents, move to Description section
                            self.focus.card_focus = CardFocus::Description;
                        }
                    }
                    CardFocus::Children => {
                        // Navigate within children list or wrap to previous section
                        let (Some(children), Some(parents)) = (
                            self.get_current_card_children(),
                            self.get_current_card_parents(),
                        ) else {
                            self.set_error(
                                "Relationships are still loading. Try again in a moment.",
                            );
                            return should_restart;
                        };
                        if !children.is_empty() {
                            let was_at_boundary = self.relationship.children_list.navigate_up();
                            let viewport = self
                                .relationship
                                .children_list
                                .get_adjusted_viewport_height(RELATIONSHIP_VIEWPORT_RAW);
                            self.relationship
                                .children_list
                                .ensure_selected_visible(viewport);

                            if was_at_boundary {
                                // At first child or no selection, wrap to Parents section
                                self.focus.card_focus = CardFocus::Parents;
                                self.relationship.children_list.selection.clear();
                                self.relationship
                                    .parents_list
                                    .update_item_count(parents.len());
                                if !parents.is_empty() {
                                    self.relationship
                                        .parents_list
                                        .selection
                                        .jump_to_last(parents.len());
                                }
                            }
                        } else {
                            // No children, move to Parents section
                            self.focus.card_focus = CardFocus::Parents;
                        }
                    }
                    CardFocus::Title => {
                        // When at Title, wrap backward to Children and select last child
                        let Some(children) = self.get_current_card_children() else {
                            self.set_error(
                                "Relationships are still loading. Try again in a moment.",
                            );
                            return should_restart;
                        };
                        self.focus.card_focus = CardFocus::Children;
                        self.relationship
                            .children_list
                            .update_item_count(children.len());
                        if !children.is_empty() {
                            self.relationship
                                .children_list
                                .selection
                                .jump_to_last(children.len());
                            let viewport = self
                                .relationship
                                .children_list
                                .get_adjusted_viewport_height(RELATIONSHIP_VIEWPORT_RAW);
                            self.relationship
                                .children_list
                                .ensure_selected_visible(viewport);
                        }
                    }
                    _ => {
                        // Navigate between remaining sections (Metadata, Description)
                        self.focus.card_focus = match self.focus.card_focus {
                            CardFocus::Description => CardFocus::Metadata,
                            CardFocus::Metadata => CardFocus::Title,
                            // Other cases won't reach here due to explicit handling above
                            _ => CardFocus::Title,
                        };
                    }
                }
            }
            KeyCode::Char('y') => {
                self.copy_branch_name();
            }
            KeyCode::Char('Y') => {
                self.copy_git_checkout_command();
            }
            KeyCode::Char('e') => {
                should_restart = self.edit_card_detail_focused_field(terminal, event_handler);
            }
            KeyCode::Char('d') => {
                self.handle_archive_card();
                self.pop_mode();
                self.selection.active_card_id = None;
                self.focus.card_focus = CardFocus::Title;
            }
            KeyCode::Char('a') => {
                self.handle_assign_sprint_shortcut();
            }
            KeyCode::Char('p') => {
                self.open_dialog(DialogMode::SetCardPoints);
            }
            KeyCode::Char('P') => {
                let priority_idx = self.get_current_priority_selection_index();
                self.dialog_input.priority_selection.set(Some(priority_idx));
                self.open_dialog(DialogMode::SetCardPriority);
            }
            KeyCode::Char('r') => {
                self.handle_manage_parents();
            }
            KeyCode::Char('R') => {
                self.handle_manage_children();
            }
            KeyCode::Char('l') => {
                self.handle_manage_labels();
            }
            KeyCode::Enter => match self.focus.card_focus {
                CardFocus::Parents => self.navigate_to_selected_parent(),
                CardFocus::Children => self.navigate_to_selected_child(),
                _ => {}
            },
            KeyCode::Backspace | KeyCode::Char('h')
                if self.focus.card_focus != CardFocus::Title
                    && self.focus.card_focus != CardFocus::Metadata
                    && self.focus.card_focus != CardFocus::Description =>
            {
                self.return_to_previous_card_from_detail_history();
            }
            _ => {}
        }
        should_restart
    }

    pub fn handle_board_detail_key(
        &mut self,
        key_code: KeyCode,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        if let KeyCode::Char('e') = key_code {
            return self.handle_board_detail_edit_key(terminal, event_handler);
        }
        self.handle_board_detail_navigation_key(key_code)
    }

    fn handle_board_detail_edit_key(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        let mut should_restart = false;
        match self.focus.board_focus {
            BoardFocus::Name => {
                if let Err(e) = self.edit_board_field(terminal, event_handler, BoardField::Name) {
                    tracing::error!("Failed to edit board name: {}", e);
                    self.set_error(format!("Failed to edit board name: {}", e));
                }
                should_restart = true;
            }
            BoardFocus::Description => {
                if let Err(e) =
                    self.edit_board_field(terminal, event_handler, BoardField::Description)
                {
                    tracing::error!("Failed to edit board description: {}", e);
                    self.set_error(format!("Failed to edit board description: {}", e));
                }
                should_restart = true;
            }
            BoardFocus::Settings => {
                if let Some(board) = self.active_board() {
                    {
                        let board_id = board.id;
                        let dto = BoardSettingsDto::from_entity(board);
                        let json =
                            serde_json::to_string_pretty(&dto).unwrap_or_else(|_| "{}".to_string());
                        let temp_file = std::env::temp_dir()
                            .join(format!("kanban-board-{}-settings.json", board_id));
                        match edit_in_external_editor(terminal, event_handler, temp_file, &json) {
                            Ok(Some(new_content)) => {
                                match serde_json::from_str::<BoardSettingsDto>(&new_content) {
                                    Ok(new_dto) => {
                                        self.apply_board_settings(board_id, new_dto);
                                    }
                                    Err(e) => {
                                        tracing::error!(
                                            "Failed to parse board settings JSON: {}",
                                            e
                                        );
                                        self.set_error(format!(
                                            "Failed to parse board settings JSON: {}",
                                            e
                                        ));
                                    }
                                }
                            }
                            Ok(None) => {}
                            Err(e) => {
                                tracing::error!("Failed to edit board settings: {}", e);
                                self.set_error(format!("Failed to edit board settings: {}", e));
                            }
                        }
                        should_restart = true;
                    }
                }
            }
            BoardFocus::Sprints => {}
            BoardFocus::Columns => {}
        }
        should_restart
    }

    pub fn apply_board_settings(&mut self, board_id: uuid::Uuid, dto: BoardSettingsDto) {
        let cmd = kanban_domain::commands::Command::Board(
            kanban_domain::commands::BoardCommand::ApplySettings(
                kanban_domain::commands::ApplyBoardSettings { board_id, dto },
            ),
        );
        match self.ctx.execute_command(cmd) {
            Ok(inv) => self.resolve_after_command(inv),
            Err(e) => {
                tracing::error!("Failed to apply board settings: {}", e);
                self.set_error(format!("Failed to apply board settings: {}", e));
            }
        }
    }

    fn handle_board_detail_navigation_key(&mut self, key_code: KeyCode) -> bool {
        let should_restart = false;
        match key_code {
            KeyCode::Esc => {
                if self.filter.column_search.is_active {
                    self.filter.column_search.deactivate();
                    return should_restart;
                }
                self.pop_mode();
                self.focus.board_focus = BoardFocus::Name;
            }
            KeyCode::Char('/') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.filter.column_search.activate();
                    self.push_mode(AppMode::Search);
                }
            }
            KeyCode::Char('1') => {
                self.focus.board_focus = BoardFocus::Name;
            }
            KeyCode::Char('2') => {
                self.focus.board_focus = BoardFocus::Description;
            }
            KeyCode::Char('3') => {
                self.focus.board_focus = BoardFocus::Settings;
            }
            KeyCode::Char('4') => {
                self.focus.board_focus = BoardFocus::Sprints;
            }
            KeyCode::Char('5') => {
                self.focus.board_focus = BoardFocus::Columns;
            }
            KeyCode::Char('n') => {
                if self.focus.board_focus == BoardFocus::Sprints {
                    self.handle_create_sprint_key();
                } else if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_create_column_key();
                }
            }
            KeyCode::Char('r') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_rename_column_key();
                }
            }
            KeyCode::Char('d') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_delete_column_key();
                }
            }
            KeyCode::Char('s') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_set_column_default_status_key();
                }
            }
            KeyCode::Char('J') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_move_column_down();
                }
            }
            KeyCode::Char('K') => {
                if self.focus.board_focus == BoardFocus::Columns {
                    self.handle_move_column_up();
                }
            }
            KeyCode::Char('j') | KeyCode::Down => match self.focus.board_focus {
                BoardFocus::Sprints => {
                    if let Some(board_id) = self.board_in_context().map(|board| board.id) {
                        match self.board_sprints_view(board_id) {
                            LoadState::Loaded(sprints) => {
                                let sprint_count = sprints.len();
                                let current_idx = self.selection.sprint.get().unwrap_or(0);
                                if sprint_count == 0 || current_idx >= sprint_count - 1 {
                                    if self.visible_board_columns(board_id).is_loaded() {
                                        self.focus.board_focus = BoardFocus::Columns;
                                        self.enter_column_focus(board_id, false);
                                    } else {
                                        self.set_error("Columns are not loaded yet");
                                    }
                                } else {
                                    self.selection.sprint.next(sprint_count);
                                }
                            }
                            _ => self.set_error("Sprints are not loaded yet"),
                        }
                    }
                }
                BoardFocus::Columns => {
                    if let Some(board_id) = self.board_in_context().map(|board| board.id) {
                        if self.visible_board_columns(board_id).is_loaded() {
                            let column_count = self.column_count_for_board(board_id);
                            self.dialog_input
                                .column_list
                                .update_item_count(column_count);
                            let current_idx = self
                                .dialog_input
                                .column_list
                                .get_selected_index()
                                .unwrap_or(0);
                            if column_count > 0 && current_idx >= column_count - 1 {
                                self.focus.board_focus = BoardFocus::Name;
                                self.selection.sprint.set(Some(0));
                            } else {
                                self.dialog_input.column_list.navigate_down();
                            }
                        } else {
                            self.set_error("Columns are not loaded yet");
                        }
                    }
                }
                _ => {
                    self.focus.board_focus = match self.focus.board_focus {
                        BoardFocus::Name => BoardFocus::Description,
                        BoardFocus::Description => BoardFocus::Settings,
                        BoardFocus::Settings => BoardFocus::Sprints,
                        BoardFocus::Sprints => BoardFocus::Columns,
                        BoardFocus::Columns => BoardFocus::Name,
                    };
                    if self.focus.board_focus == BoardFocus::Sprints {
                        self.selection.sprint.set(Some(0));
                    } else if self.focus.board_focus == BoardFocus::Columns {
                        if let Some(board_id) = self.board_in_context().map(|b| b.id) {
                            self.enter_column_focus(board_id, false);
                        }
                    }
                }
            },
            KeyCode::Char('k') | KeyCode::Up => match self.focus.board_focus {
                BoardFocus::Sprints => {
                    let current_idx = self.selection.sprint.get().unwrap_or(0);
                    if current_idx == 0 {
                        self.focus.board_focus = BoardFocus::Settings;
                    } else {
                        self.selection.sprint.prev();
                    }
                }
                BoardFocus::Columns => {
                    let board_id = self.board_in_context().map(|b| b.id);
                    let columns_ready = match board_id {
                        None => true,
                        Some(id) => self.visible_board_columns(id).is_loaded(),
                    };
                    if !columns_ready {
                        self.set_error("Columns are not loaded yet");
                    } else {
                        let column_count = board_id
                            .map(|id| self.column_count_for_board(id))
                            .unwrap_or(0);
                        self.dialog_input
                            .column_list
                            .update_item_count(column_count);
                        let was_at_top = self.dialog_input.column_list.navigate_up();
                        if was_at_top {
                            match board_id.map(|id| self.board_sprints_view(id)) {
                                None => self.focus.board_focus = BoardFocus::Settings,
                                Some(LoadState::Loaded(sprints)) => {
                                    self.focus.board_focus = BoardFocus::Sprints;
                                    self.selection
                                        .sprint
                                        .set(Some(sprints.len().saturating_sub(1)));
                                }
                                Some(_) => self.set_error("Sprints are not loaded yet"),
                            }
                        }
                    }
                }
                _ => {
                    self.focus.board_focus = match self.focus.board_focus {
                        BoardFocus::Name => BoardFocus::Columns,
                        BoardFocus::Description => BoardFocus::Name,
                        BoardFocus::Settings => BoardFocus::Description,
                        BoardFocus::Sprints => BoardFocus::Settings,
                        BoardFocus::Columns => BoardFocus::Sprints,
                    };
                    if self.focus.board_focus == BoardFocus::Columns {
                        if let Some(board_id) = self.board_in_context().map(|b| b.id) {
                            self.enter_column_focus(board_id, true);
                        }
                    }
                }
            },
            KeyCode::Enter | KeyCode::Char(' ') => {
                if self.focus.board_focus == BoardFocus::Sprints {
                    if let Some(sprint_idx) = self.selection.sprint.get() {
                        let board_ctx = self.board_in_context().map(|b| b.id);
                        if let Some(board_id) = board_ctx {
                            match self.board_sprints_view(board_id) {
                                LoadState::Loaded(sprints) => {
                                    let sprint_id = sprints.get(sprint_idx).map(|s| s.id);
                                    if let Some(sprint_id) = sprint_id {
                                        self.selection.active_sprint_id = Some(sprint_id);
                                        self.selection.active_board_id = Some(board_id);
                                        self.populate_sprint_task_lists(sprint_id);
                                        self.push_mode(AppMode::SprintDetail);
                                    }
                                }
                                _ => self.set_error("Sprints are not loaded yet"),
                            }
                        }
                    }
                }
            }
            KeyCode::Char('p') if self.focus.board_focus == BoardFocus::Settings => {
                if let Some(current_prefix) = self
                    .active_board()
                    .map(|b| b.sprint_prefix.clone().unwrap_or_default())
                {
                    self.input.set(current_prefix);
                    self.open_dialog(DialogMode::SetBranchPrefix);
                }
            }
            _ => {}
        }
        should_restart
    }

    /// Carry over the active sprint's uncompleted tasks if it is eligible
    /// (Completed or Cancelled); no-op otherwise, matching the direct `M`
    /// keypress's existing guard exactly.
    pub(crate) fn carry_over_active_sprint_if_eligible(&mut self) {
        if let Some(sprint_id) = self.selection.active_sprint_id {
            match self.model.sprint_by_id_state(sprint_id) {
                LoadState::Loaded(sprint) => {
                    use kanban_domain::SprintStatus;
                    if sprint.status == SprintStatus::Completed
                        || sprint.status == SprintStatus::Cancelled
                    {
                        self.handle_carry_over_for_sprint(sprint_id);
                    }
                }
                LoadState::Missing => {}
                _ => self.set_error("Sprint is not loaded yet"),
            }
        }
    }

    /// Edit whichever Card Detail field is currently focused: `Title`/
    /// `Description` open the inline editor, `Metadata` opens the card's JSON
    /// in an external editor. `Parents`/`Children` are no-ops here (`r`/`R`
    /// manage those). Returns whether the terminal needs restarting.
    pub(crate) fn edit_card_detail_focused_field(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        match self.focus.card_focus {
            CardFocus::Title => {
                if let Err(e) = self.edit_card_field(terminal, event_handler, CardField::Title) {
                    tracing::error!("Failed to edit title: {}", e);
                    self.set_error(format!("Failed to edit title: {}", e));
                }
                true
            }
            CardFocus::Description => {
                if let Err(e) =
                    self.edit_card_field(terminal, event_handler, CardField::Description)
                {
                    tracing::error!("Failed to edit description: {}", e);
                    self.set_error(format!("Failed to edit description: {}", e));
                }
                true
            }
            CardFocus::Metadata => self.edit_card_metadata_field(terminal, event_handler),
            CardFocus::Parents | CardFocus::Children => false,
        }
    }

    fn edit_card_metadata_field(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        let Some(card) = self.get_card_for_detail_view() else {
            return false;
        };
        let card_id = card.id;
        let dto = CardMetadataDto::from_entity(&card);
        let json = serde_json::to_string_pretty(&dto).unwrap_or_else(|_| "{}".to_string());
        let temp_file = std::env::temp_dir().join(format!("kanban-card-{}-metadata.json", card_id));
        match edit_in_external_editor(terminal, event_handler, temp_file, &json) {
            Ok(Some(new_content)) => match serde_json::from_str::<CardMetadataDto>(&new_content) {
                Ok(new_dto) => {
                    self.apply_card_metadata(card_id, new_dto);
                }
                Err(e) => {
                    tracing::error!("Failed to parse metadata JSON: {}", e);
                    self.set_error(format!("Failed to parse metadata JSON: {}", e));
                }
            },
            Ok(None) => {}
            Err(e) => {
                tracing::error!("Failed to edit metadata: {}", e);
                self.set_error(format!("Failed to edit metadata: {}", e));
            }
        }
        true
    }

    pub fn apply_card_metadata(&mut self, card_id: uuid::Uuid, dto: CardMetadataDto) {
        let cmd = kanban_domain::commands::Command::Card(
            kanban_domain::commands::CardCommand::ApplyMetadata(
                kanban_domain::commands::ApplyCardMetadata { card_id, dto },
            ),
        );
        match self.ctx.execute_command(cmd) {
            Ok(inv) => self.resolve_after_command(inv),
            Err(e) => {
                tracing::error!("Failed to apply metadata: {}", e);
                self.set_error(format!("Failed to apply metadata: {}", e));
            }
        }
    }

    /// The single card highlighted in whichever sprint-detail panel is active
    /// (uncompleted or completed), for single-target actions like assign-to-
    /// sprint or clipboard copy (as opposed to the multi-select-driven `c`/`d`).
    pub(crate) fn sprint_detail_selected_card_id(&self) -> Option<uuid::Uuid> {
        match self.sprint_view.panel {
            SprintTaskPanel::Uncompleted => self
                .sprint_view
                .uncompleted_component
                .get_selected_card_id(),
            SprintTaskPanel::Completed => {
                self.sprint_view.completed_component.get_selected_card_id()
            }
        }
    }

    /// Open the assign-to-sprint picker for the active card, primed to its
    /// current sprint (if any). No-op if the card's board has no sprints to
    /// assign to.
    fn handle_assign_sprint_shortcut(&mut self) {
        if let Some(board) = self.active_board().cloned() {
            match self.board_sprints_view(board.id) {
                LoadState::Loaded(all_sprints) => {
                    if !all_sprints.is_empty() {
                        let current_sprint_id = self
                            .selection
                            .active_card_id
                            .and_then(|id| self.model.card_by_id_state(id).loaded().copied())
                            .and_then(|c| c.sprint_id);
                        self.dialog_input
                            .assign_sprint_picker
                            .reset_for_card_assignment(
                                current_sprint_id,
                                &all_sprints,
                                &board,
                                chrono::Utc::now(),
                            );
                        self.open_dialog(DialogMode::AssignCardToSprint);
                    }
                }
                _ => self.set_error("Sprints are not loaded yet"),
            }
        }
    }

    /// Activate `card_id` and open the assign-to-sprint picker for it, primed
    /// to its current sprint (if any). No-op if the card's board has no
    /// sprints to assign to.
    fn open_assign_sprint_dialog_for(&mut self, card_id: uuid::Uuid) {
        if self.activate_card(card_id) {
            if let Some(board) = self.active_board().cloned() {
                match self.board_sprints_view(board.id) {
                    LoadState::Loaded(all_sprints) => {
                        if !all_sprints.is_empty() {
                            let current_sprint_id = self
                                .model
                                .card_by_id_state(card_id)
                                .loaded()
                                .copied()
                                .and_then(|c| c.sprint_id);
                            self.dialog_input
                                .assign_sprint_picker
                                .reset_for_card_assignment(
                                    current_sprint_id,
                                    &all_sprints,
                                    &board,
                                    chrono::Utc::now(),
                                );
                            self.open_dialog(DialogMode::AssignCardToSprint);
                        }
                    }
                    _ => self.set_error("Sprints are not loaded yet"),
                }
            }
        }
    }

    pub fn handle_sprint_detail_key(&mut self, key_code: KeyCode) {
        match key_code {
            KeyCode::Esc => {
                self.pop_mode();
                self.focus.board_focus = BoardFocus::Sprints;
                self.selection.active_sprint_id = None;
            }
            KeyCode::Char('a') => {
                self.handle_activate_sprint_key();
            }
            KeyCode::Char('c') => {
                let selected = if self.sprint_view.panel == SprintTaskPanel::Uncompleted {
                    self.sprint_view.uncompleted_component.get_multi_selected()
                } else {
                    vec![]
                };
                if !selected.is_empty() {
                    self.toggle_completion_for_card_ids(selected);
                    self.sprint_view.uncompleted_component.clear_multi_select();
                } else {
                    self.handle_complete_sprint_key();
                }
            }
            KeyCode::Char('d') => {
                let selected = if self.sprint_view.panel == SprintTaskPanel::Uncompleted {
                    self.sprint_view.uncompleted_component.get_multi_selected()
                } else {
                    vec![]
                };
                if !selected.is_empty() {
                    self.start_delete_animations_for_card_ids(selected);
                    self.sprint_view.uncompleted_component.clear_multi_select();
                }
            }
            KeyCode::Char('s') => {
                if let Some(card_id) = self.sprint_detail_selected_card_id() {
                    self.open_assign_sprint_dialog_for(card_id);
                }
            }
            KeyCode::Char('y') => {
                if let Some(card_id) = self.sprint_detail_selected_card_id() {
                    if self.activate_card(card_id) {
                        self.copy_branch_name();
                    }
                }
            }
            KeyCode::Char('Y') => {
                if let Some(card_id) = self.sprint_detail_selected_card_id() {
                    if self.activate_card(card_id) {
                        self.copy_git_checkout_command();
                    }
                }
            }
            KeyCode::Char('p') => {
                if let Some(sprint_id) = self.selection.active_sprint_id {
                    match self.model.sprint_by_id_state(sprint_id) {
                        LoadState::Loaded(sprint) => {
                            let current_prefix = sprint.prefix.clone().unwrap_or_else(String::new);
                            self.input.set(current_prefix);
                            self.open_dialog(DialogMode::SetSprintPrefix);
                        }
                        LoadState::Missing => {}
                        _ => self.set_error("Sprint is not loaded yet"),
                    }
                }
            }
            KeyCode::Char('C') => {
                if let Some(sprint_id) = self.selection.active_sprint_id {
                    match self.model.sprint_by_id_state(sprint_id) {
                        LoadState::Loaded(sprint) => {
                            let current_prefix =
                                sprint.card_prefix.clone().unwrap_or_else(String::new);
                            self.input.set(current_prefix);
                            self.open_dialog(DialogMode::SetSprintCardPrefix);
                        }
                        LoadState::Missing => {}
                        _ => self.set_error("Sprint is not loaded yet"),
                    }
                }
            }
            KeyCode::Char('o') => {
                let sort_idx = self.get_current_sort_field_selection_index();
                self.filter.sort_field_selection.set(Some(sort_idx));
                self.open_dialog(DialogMode::OrderCards);
            }
            KeyCode::Char('O') => {
                if let Some(current_order) = self.filter.current_sort_order {
                    let new_order = current_order.toggled();
                    self.filter.current_sort_order = Some(new_order);

                    if let Some(field) = self.filter.current_sort_field {
                        self.apply_sort_to_sprint_lists(field, new_order);
                        tracing::info!("Toggled sort order to: {:?}", new_order);
                    }
                }
            }
            KeyCode::Char('M') => {
                self.carry_over_active_sprint_if_eligible();
            }
            KeyCode::Char('h') | KeyCode::Left => {
                if let Some(sprint_id) = self.selection.active_sprint_id {
                    match self.model.sprint_by_id_state(sprint_id) {
                        LoadState::Loaded(sprint) => {
                            if sprint.status == kanban_domain::SprintStatus::Completed {
                                self.sprint_view.panel = SprintTaskPanel::Uncompleted;
                            }
                        }
                        LoadState::Missing => {}
                        _ => self.set_error("Sprint is not loaded yet"),
                    }
                }
            }
            KeyCode::Char('l') | KeyCode::Right => {
                if let Some(sprint_id) = self.selection.active_sprint_id {
                    match self.model.sprint_by_id_state(sprint_id) {
                        LoadState::Loaded(sprint) => {
                            if sprint.status == kanban_domain::SprintStatus::Completed {
                                self.sprint_view.panel = SprintTaskPanel::Completed;
                            }
                        }
                        LoadState::Missing => {}
                        _ => self.set_error("Sprint is not loaded yet"),
                    }
                }
            }
            _ => {
                let action = {
                    let active_component = match self.sprint_view.panel {
                        SprintTaskPanel::Uncompleted => &mut self.sprint_view.uncompleted_component,
                        SprintTaskPanel::Completed => &mut self.sprint_view.completed_component,
                    };
                    active_component.handle_key(key_code)
                };

                if let Some(action) = action {
                    use kanban_view::card_list_component::CardListAction;

                    match action {
                        CardListAction::Select(card_id) => {
                            if self.activate_card(card_id) {
                                self.push_mode(AppMode::CardDetail);
                                self.refresh_relationship_counts();
                                self.focus.card_focus = CardFocus::Title;
                            }
                        }
                        CardListAction::Edit(card_id) => {
                            if self.activate_card(card_id) {
                                self.push_mode(AppMode::CardDetail);
                                self.refresh_relationship_counts();
                                self.focus.card_focus = CardFocus::Title;
                            }
                        }
                        CardListAction::Complete(card_id) => {
                            match self.model.card_by_id_state(card_id) {
                                LoadState::Loaded(card) => {
                                    use kanban_domain::CardStatus;
                                    let new_status = if card.status == CardStatus::Done {
                                        CardStatus::Todo
                                    } else {
                                        CardStatus::Done
                                    };

                                    match self.ctx.update_card_impl(
                                        card_id,
                                        kanban_domain::CardUpdate {
                                            status: Some(new_status),
                                            ..Default::default()
                                        },
                                    ) {
                                        Ok((_, inv)) => self.resolve_after_command(inv),
                                        Err(e) => {
                                            tracing::error!(
                                                "Failed to toggle card completion: {}",
                                                e
                                            );
                                            self.set_error(format!(
                                                "Failed to toggle card completion: {}",
                                                e
                                            ));
                                        }
                                    }
                                }
                                LoadState::Missing => {}
                                _ => self.set_error("Cards are not loaded yet"),
                            }
                        }
                        CardListAction::TogglePriority(card_id) => {
                            if self.activate_card(card_id) {
                                let priority_idx = self.get_current_priority_selection_index();
                                self.dialog_input.priority_selection.set(Some(priority_idx));
                                self.open_dialog(DialogMode::SetCardPriority);
                            }
                        }
                        CardListAction::AssignSprint(card_id)
                        | CardListAction::ReassignSprint(card_id) => {
                            self.open_assign_sprint_dialog_for(card_id);
                        }
                        CardListAction::Sort => {
                            let sort_idx = self.get_current_sort_field_selection_index();
                            self.filter.sort_field_selection.set(Some(sort_idx));
                            self.open_dialog(DialogMode::OrderCards);
                        }
                        CardListAction::OrderCards => {
                            if let Some(current_order) = self.filter.current_sort_order {
                                let new_order = match current_order {
                                    kanban_domain::SortOrder::Ascending => {
                                        kanban_domain::SortOrder::Descending
                                    }
                                    kanban_domain::SortOrder::Descending => {
                                        kanban_domain::SortOrder::Ascending
                                    }
                                };
                                self.filter.current_sort_order = Some(new_order);

                                if let Some(field) = self.filter.current_sort_field {
                                    self.apply_sort_to_sprint_lists(field, new_order);
                                    tracing::info!("Toggled sort order to: {:?}", new_order);
                                }
                            }
                        }
                        CardListAction::MoveColumn(card_id, is_right) => {
                            let card = match self.model.card_by_id_state(card_id) {
                                LoadState::Loaded(card) => card.clone(),
                                LoadState::Missing => return,
                                _ => {
                                    self.set_error("Cards are not loaded yet");
                                    return;
                                }
                            };

                            let direction = if is_right {
                                kanban_domain::card_lifecycle::MoveDirection::Right
                            } else {
                                kanban_domain::card_lifecycle::MoveDirection::Left
                            };

                            let board = self.active_board().cloned();
                            let move_result = match board {
                                Some(board) => match self.board_columns_view(board.id) {
                                    LoadState::Loaded(columns) => {
                                        match self.controller.live_cards() {
                                            LoadState::Loaded(cards) => {
                                                kanban_domain::card_lifecycle::compute_card_column_move(
                                                    &card, &board, &columns, cards, direction,
                                                )
                                            }
                                            _ => {
                                                self.set_error("Cards are not loaded yet");
                                                None
                                            }
                                        }
                                    }
                                    _ => {
                                        self.set_error("Columns are not loaded yet");
                                        None
                                    }
                                },
                                None => None,
                            };

                            if let Some(result) = move_result {
                                match self.ctx.move_card_impl(
                                    card_id,
                                    result.target_column_id,
                                    None,
                                ) {
                                    Ok((_, inv)) => self.resolve_after_command(inv),
                                    Err(e) => {
                                        tracing::error!("Failed to move card: {}", e);
                                        self.set_error(format!("Failed to move card: {}", e));
                                    }
                                }
                            }
                        }
                        CardListAction::Create => {
                            self.prime_create_card_column_field();
                            self.prime_create_card_sprint_field();
                            self.open_dialog(DialogMode::CreateCard);
                            self.input.clear();
                        }
                        CardListAction::ToggleMultiSelect(card_id) => {
                            let component = match self.sprint_view.panel {
                                SprintTaskPanel::Uncompleted => {
                                    &mut self.sprint_view.uncompleted_component
                                }
                                SprintTaskPanel::Completed => {
                                    &mut self.sprint_view.completed_component
                                }
                            };
                            component.toggle_multi_select(card_id);
                        }
                        CardListAction::ClearMultiSelect => {
                            let component = match self.sprint_view.panel {
                                SprintTaskPanel::Uncompleted => {
                                    &mut self.sprint_view.uncompleted_component
                                }
                                SprintTaskPanel::Completed => {
                                    &mut self.sprint_view.completed_component
                                }
                            };
                            component.clear_multi_select();
                        }
                        CardListAction::SelectAll => {
                            let component = match self.sprint_view.panel {
                                SprintTaskPanel::Uncompleted => {
                                    &mut self.sprint_view.uncompleted_component
                                }
                                SprintTaskPanel::Completed => {
                                    &mut self.sprint_view.completed_component
                                }
                            };
                            component.select_all();
                        }
                    }
                }

                // Sync component selection back to CardList for rendering
                let (active_component, active_card_list) = match self.sprint_view.panel {
                    SprintTaskPanel::Uncompleted => (
                        &self.sprint_view.uncompleted_component,
                        &mut self.sprint_view.uncompleted_cards,
                    ),
                    SprintTaskPanel::Completed => (
                        &self.sprint_view.completed_component,
                        &mut self.sprint_view.completed_cards,
                    ),
                };
                active_card_list.set_selected_index(active_component.get_selected_index());
            }
        }
    }

    pub fn handle_manage_parents(&mut self) {
        let Some(active_id) = self.selection.active_card_id else {
            return;
        };
        let Some(card) = self.model.card_by_id_state(active_id).loaded().copied() else {
            return;
        };
        let card_id = card.id;
        let card_column_id = card.column_id;

        let board_id = match self.model.column_by_id_state(card_column_id) {
            LoadState::Loaded(column) => column.board_id,
            LoadState::Missing => return,
            _ => {
                self.set_error("Column is not loaded yet");
                return;
            }
        };

        let column_ids: std::collections::HashSet<_> = match self.board_columns_view(board_id) {
            LoadState::Loaded(columns) => columns.iter().map(|c| c.id).collect(),
            _ => {
                self.set_error("Columns are not loaded yet");
                return;
            }
        };

        let Some(graph) = self.model.graph_state().loaded() else {
            self.set_error("Relationships are still loading. Try again in a moment.");
            return;
        };
        let descendants = graph.descendants(card_id);

        let archived_ids = self.board_archived_ids(board_id);
        let target_is_archived = archived_ids.contains(&card_id);

        let LoadState::Loaded((cards, archived)) = self.board_candidate_cards() else {
            self.set_error("Cards are not loaded yet");
            return;
        };
        let eligible_cards: Vec<_> = cards
            .iter()
            .chain(archived.iter())
            .filter(|c| column_ids.contains(&c.column_id))
            .filter(|c| c.id != card_id)
            .filter(|c| !descendants.contains(&c.id))
            .filter(|c| target_is_archived || !archived_ids.contains(&c.id))
            .map(|c| c.id)
            .collect();

        let current_parents: std::collections::HashSet<_> =
            graph.parents(card_id).into_iter().collect();

        self.relationship.open_popup_list(eligible_cards.len());
        self.relationship.card_ids = eligible_cards;
        self.relationship.selected = current_parents;
        self.relationship.search.clear();

        self.open_dialog(DialogMode::ManageParents);
    }

    /// Open the Manage Labels dialog for the active card, priming the managed
    /// card (its key + `Card.labels`) and a snapshot of the global label registry.
    pub fn handle_manage_labels(&mut self) {
        let Some(active_id) = self.selection.active_card_id else {
            return;
        };
        let Some(card) = self.model.card_by_id_state(active_id).loaded().copied() else {
            return;
        };
        let registry = match self.ctx.list_labels() {
            Ok(labels) => labels,
            Err(e) => {
                self.set_error(format!("Failed to load labels: {e}"));
                return;
            }
        };
        let cards = vec![crate::app::ManagedCard {
            key: format!("{}-{}", card.prefix, card.card_number),
            labels: card.labels.clone(),
        }];
        self.label_manager.card_ids = vec![active_id];
        // `refresh` defaults the cursor to the first selectable row, so no
        // separate initial-selection step is needed here.
        self.label_manager.refresh(cards, registry);
        self.open_dialog(DialogMode::ManageLabels);
    }

    /// Open the Manage Labels dialog from the card list. When multi-select is
    /// active every selected card is managed and each change applies to all of
    /// them (the "Applied" section shows the labels they all share); otherwise
    /// the single selected card is managed.
    pub fn handle_manage_labels_from_list(&mut self) {
        if self.focus.active != crate::app::Focus::Cards {
            return;
        }
        let card_ids: Vec<uuid::Uuid> = if self.multi_select.selected_cards.is_empty() {
            match self.get_selected_card_id() {
                Some(id) => vec![id],
                None => return,
            }
        } else {
            self.multi_select.selected_cards.iter().copied().collect()
        };
        if card_ids.is_empty() {
            return;
        }
        let registry = match self.ctx.list_labels() {
            Ok(labels) => labels,
            Err(e) => {
                self.set_error(format!("Failed to load labels: {e}"));
                return;
            }
        };
        let cards: Vec<crate::app::ManagedCard> = card_ids
            .iter()
            .filter_map(|id| self.model.card_by_id_state(*id).loaded().copied())
            .map(|c| crate::app::ManagedCard {
                key: format!("{}-{}", c.prefix, c.card_number),
                labels: c.labels.clone(),
            })
            .collect();
        self.label_manager.card_ids = card_ids;
        self.label_manager.refresh(cards, registry);
        self.open_dialog(DialogMode::ManageLabels);
    }

    /// Dispatch a key press in the Manage Labels dialog to the service.
    pub fn handle_manage_labels_popup(
        &mut self,
        key_code: KeyCode,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
    ) -> bool {
        // The "New label" row has two sub-states (create_insert on
        // LabelManagerState):
        //
        //   INSERT (red border)  – cursor arrived via navigation or the user
        //                            typed a character; typed chars fill the
        //                            input buffer, j/k are typed as chars,
        //                            ESC → normal mode, Enter confirms.
        //   NORMAL (cyan border)   – cursor is on the row, not typing; j/k
        //                            navigate the dialog list, any char →
        //                            INSERT + typed, ESC → close dialog,
        //                            Enter confirms.
        //
        // Physical arrow keys (Up/Down) always navigate in both modes.
        if matches!(self.label_manager.current_row(), Some(LabelRow::Create)) {
            let in_insert = self.label_manager.create_insert;

            // --- Navigation: arrows always, j/k in normal mode only ---
            let arrow_nav = matches!(key_code, KeyCode::Up | KeyCode::Down);
            let jk_nav = !in_insert && matches!(key_code, KeyCode::Char('j') | KeyCode::Char('k'));
            if arrow_nav || jk_nav {
                let is_down = matches!(key_code, KeyCode::Down | KeyCode::Char('j'));
                if is_down {
                    self.label_manager.navigate_down();
                } else {
                    self.label_manager.navigate_up();
                }
                // If the cursor moved off the Create row, exit insert mode.
                // If it clamped and stayed (e.g. Down at the last row),
                // keeping the current mode is the correct no-op.
                if self.label_manager.current_row() != Some(LabelRow::Create) {
                    self.label_manager.create_insert = false;
                }
                return false;
            }

            match key_code {
                KeyCode::Esc => {
                    if in_insert {
                        // INSERT → NORMAL: stay on the Create row, border
                        // reverts to cyan, typed text is kept in the buffer.
                        self.label_manager.create_insert = false;
                    } else {
                        // NORMAL: close the dialog (existing behaviour).
                        self.input.clear();
                        self.label_manager.selection.clear();
                        self.pop_mode();
                    }
                    return false;
                }
                KeyCode::Enter => {
                    // Confirm (both modes): create or open the editor.
                    // Note: Char(' ') is NOT confirm here; space is an ordinary
                    // typed character on the Create row (handled by the _ arm).
                    if self.input.is_empty() {
                        self.input.clear();
                        self.label_manager.create_insert = false;
                        // Empty: open the full shape editor to set name, color
                        // and description (the pre-existing create path).
                        return self.edit_label(terminal, event_handler, None);
                    }
                    let name = self.input.as_str().trim().to_string();
                    self.input.clear();
                    self.label_manager.create_insert = false;
                    self.create_label_from_input(name);
                    return false;
                }
                KeyCode::Char('i') | KeyCode::Char('n') if !in_insert => {
                    // NORMAL → INSERT: switch to insert mode without typing
                    // the key (like vim's `i` — pure mode switch).
                    // Both `i` and `n` are accepted.
                    self.label_manager.create_insert = true;
                    return false;
                }
                _ => {
                    // Typing a character (incl. j/k in insert mode), backspace,
                    // or a text-cursor key (left/right/home/end).
                    // Enters/stays in INSERT mode and delegates to the shared
                    // input handler for the actual buffer operation.
                    // return stops fall-through to resolve(), which would map
                    // Char(' ') (and similar) to LabelAction::CreateLabel.
                    self.label_manager.create_insert = true;
                    let _ = handle_dialog_input(&mut self.input, key_code, true);
                    return false;
                }
            }
        }
        let card_ids = self.label_manager.card_ids.clone();
        if card_ids.is_empty() {
            return false;
        }
        let action = self.label_manager.resolve(key_code);
        match action {
            LabelAction::Close => {
                self.label_manager.selection.clear();
                self.pop_mode();
            }
            LabelAction::NavigateDown | LabelAction::NavigateUp => {
                // resolve() already moved the cursor.  We reach this arm only
                // when the cursor was NOT on the Create row before the key
                // (that branch intercepts j/k first).  If we ended up on the
                // Create row, activate insert mode: "selecting focus on the
                // input box enters input mode" (green border, ready to type).
                if self.label_manager.current_row() == Some(LabelRow::Create) {
                    self.label_manager.create_insert = true;
                }
            }
            LabelAction::RemoveFromCard(name) => self.remove_label_from_card(&name, &card_ids),
            LabelAction::ApplyToCard(name) => self.apply_label_to_card(&name, &card_ids),
            LabelAction::DeleteLabel(name) => self.delete_label(&name, &card_ids),
            LabelAction::EditLabel(name) => {
                return self.edit_label(terminal, event_handler, Some(name));
            }
            LabelAction::CreateLabel => return self.edit_label(terminal, event_handler, None),
            LabelAction::None => {}
        }
        false
    }

    /// Apply a registry label to every managed card (auto-registering it if
    /// missing), then re-read the cards and registry back into the dialog.
    fn apply_label_to_card(&mut self, label_name: &str, card_ids: &[uuid::Uuid]) {
        match self
            .ctx
            .assign_label_to_cards_impl(label_name.to_string(), card_ids.to_vec())
        {
            Ok((_, inv)) => {
                self.resolve_after_command(inv);
                let n = card_ids.len();
                let scope = if n == 1 {
                    "card".to_string()
                } else {
                    format!("{n} cards")
                };
                self.set_success(format!("Label \"{label_name}\" applied to {scope}"));
                self.refresh_label_manager(card_ids);
            }
            Err(e) => {
                tracing::error!("Failed to apply label: {e}");
                self.set_error(format!("Failed to apply label: {e}"));
            }
        }
    }

    /// Create a label from a typed name (no color or description). This is
    /// registry-only: it does not assign the label to any card. Assigning a
    /// label to card(s) is always an explicit step (the row's apply action),
    /// so a multi-select in the list view never silently labels the selected
    /// cards. The full shape editor (name + color + description) is reachable
    /// by confirming the row with an empty input (the `edit_label` create
    /// path) and behaves the same way on a plain create.
    fn create_label_from_input(&mut self, name: String) {
        let label = Label::named(name);
        let name = label.name.clone();
        match self.ctx.upsert_label_impl(label) {
            Ok((_, inv)) => {
                self.resolve_after_command(inv);
                self.set_success(format!("Label \"{name}\" created"));
                let card_ids = self.label_manager.card_ids.clone();
                self.refresh_label_manager(&card_ids);
            }
            Err(e) => {
                tracing::error!("Failed to create label: {e}");
                self.set_error(format!("Failed to create label: {e}"));
            }
        }
    }

    /// Remove a label from every managed card, leaving the registry entry
    /// intact.
    fn remove_label_from_card(&mut self, label_name: &str, card_ids: &[uuid::Uuid]) {
        match self
            .ctx
            .remove_label_from_cards_impl(label_name.to_string(), card_ids.to_vec())
        {
            Ok((_, inv)) => {
                self.resolve_after_command(inv);
                let n = card_ids.len();
                let scope = if n == 1 {
                    "card".to_string()
                } else {
                    format!("{n} cards")
                };
                self.set_success(format!("Label \"{label_name}\" removed from {scope}"));
                self.refresh_label_manager(card_ids);
            }
            Err(e) => {
                tracing::error!("Failed to remove label: {e}");
                self.set_error(format!("Failed to remove label: {e}"));
            }
        }
    }

    /// Delete a label from the global registry. Every managed card may still
    /// point at it, so drop it from all of them (idempotent) so no card is left
    /// pointing at a registry entry that no longer exists.
    fn delete_label(&mut self, label_name: &str, card_ids: &[uuid::Uuid]) {
        match self.ctx.delete_label_impl(label_name.to_string()) {
            Ok(inv) => {
                self.resolve_after_command(inv);
                // A card's label may now point at a deleted registry entry; drop
                // it from every managed card (a no-op for ones not carrying it).
                if let Ok((_, inv2)) = self
                    .ctx
                    .remove_label_from_cards_impl(label_name.to_string(), card_ids.to_vec())
                {
                    self.resolve_after_command(inv2);
                }
                self.set_success(format!("Label \"{label_name}\" deleted"));
                self.refresh_label_manager(card_ids);
            }
            Err(e) => {
                tracing::error!("Failed to delete label: {e}");
                self.set_error(format!("Failed to delete label: {e}"));
            }
        }
    }

    /// Open the JSON label editor to edit (Some name) or create (None) a
    /// label, then upsert it and refresh the dialog. Rename (edit path) keeps
    /// the active card pointing at the label under its new name.
    fn edit_label(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        event_handler: &EventHandler,
        label_name: Option<String>,
    ) -> bool {
        let initial = match &label_name {
            Some(name) => match self.ctx.get_label(name) {
                Ok(label) => label.unwrap_or_else(|| Label::named(name)),
                Err(e) => {
                    self.set_error(format!("Failed to load label: {e}"));
                    return false;
                }
            },
            None => Label {
                name: String::new(),
                color: None,
                description: None,
            },
        };

        let json = if label_name.is_none() {
            // Create: emit all three fields as empty strings so the user sees
            // the full label shape in the editor (skip_serializing_if drops the
            // None color/description otherwise, leaving only "name").
            serde_json::to_string_pretty(
                &serde_json::json!({ "name": "", "color": "", "description": "" }),
            )
            .unwrap_or_else(|_| "{}".to_string())
        } else {
            // Edit: emit all three fields too, using "" for a missing
            // color/description, so the editor shows and can edit the full
            // label (serialising the Label struct would drop the None fields).
            serde_json::to_string_pretty(&serde_json::json!({
                "name": initial.name,
                "color": initial.color.as_deref().unwrap_or(""),
                "description": initial.description.as_deref().unwrap_or(""),
            }))
            .unwrap_or_else(|_| "{}".to_string())
        };
        let temp_file = std::env::temp_dir().join(match &label_name {
            Some(name) => format!("kanban-label-{name}.json"),
            None => "kanban-new-label.json".to_string(),
        });

        match edit_in_external_editor(terminal, event_handler, temp_file, &json) {
            Ok(Some(new_content)) => match serde_json::from_str::<Label>(&new_content) {
                Ok(mut label) => {
                    // Trim whitespace and normalise empty Option fields so a
                    // user leaving a field blank is stored as None, not as "".
                    label.name = label.name.trim().to_string();
                    let trimmed_or_none = |field: String| -> Option<String> {
                        let t = field.trim();
                        if t.is_empty() {
                            None
                        } else {
                            Some(t.to_string())
                        }
                    };
                    label.color = label.color.and_then(trimmed_or_none);
                    label.description = label.description.and_then(trimmed_or_none);
                    if label.name.is_empty() {
                        if label_name.is_none() {
                            // Create mode: closing the editor without a name is
                            // a no-op (user bailed before entering a name).
                            return true;
                        }
                        self.set_error("Label name is required");
                        return true;
                    }
                    // A rename is an edit (Some old name) whose new name differs.
                    let renamed = label_name.as_deref() != Some(label.name.as_str());
                    // Renaming: drop the old name from every managed card so
                    // none of them point at a stale registry entry.
                    if renamed {
                        if let Some(old) = &label_name {
                            self.drop_tag_from_managed(old);
                        }
                    }
                    match self.ctx.upsert_label_impl(label.clone()) {
                        Ok((_, inv)) => {
                            self.resolve_after_command(inv);
                            // A rename upserts by the new name, so the old
                            // registry entry would otherwise linger as a
                            // duplicate. Delete it now that the new one exists.
                            if renamed {
                                if let Some(old) = &label_name {
                                    match self.ctx.delete_label_impl(old.clone()) {
                                        Ok(dinv) => self.resolve_after_command(dinv),
                                        Err(e) => {
                                            tracing::error!(
                                                "Failed to delete old label '{old}' after rename: {e}"
                                            );
                                            self.set_error(format!(
                                                "Saved label but could not delete the old '{old}': {e}"
                                            ));
                                        }
                                    }
                                }
                            }
                            self.set_success(format!("Label \"{}\" saved", label.name));
                            let card_ids = self.label_manager.card_ids.clone();
                            if !card_ids.is_empty() {
                                self.refresh_label_manager(&card_ids);
                                // After a rename, re-apply the new name to the
                                // managed cards so they keep the label.
                                if renamed {
                                    if let Ok((_, inv)) = self
                                        .ctx
                                        .assign_label_to_cards_impl(label.name.clone(), card_ids)
                                    {
                                        self.resolve_after_command(inv);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            tracing::error!("Failed to upsert label: {e}");
                            self.set_error(format!("Failed to upsert label: {e}"));
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to parse label JSON: {e}");
                    self.set_error(format!("Failed to parse label JSON: {e}"));
                }
            },
            Ok(None) => {}
            Err(e) => {
                tracing::error!("Failed to edit label: {e}");
                self.set_error(format!("Failed to edit label: {e}"));
            }
        }
        true
    }

    /// Re-read every managed card's `labels` and the global registry into the
    /// dialog state, preserving the cursor where possible.
    fn refresh_label_manager(&mut self, card_ids: &[uuid::Uuid]) {
        let cards: Vec<crate::app::ManagedCard> = card_ids
            .iter()
            .filter_map(|id| self.model.card_by_id_state(*id).loaded().copied())
            .map(|c| crate::app::ManagedCard {
                key: format!("{}-{}", c.prefix, c.card_number),
                labels: c.labels.clone(),
            })
            .collect();
        let registry = self.ctx.list_labels().unwrap_or_default();
        self.label_manager.refresh(cards, registry);
    }

    /// Drop a label from every managed card that still carries it (skipping ones
    /// that do not), so a rename or delete never leaves a card pointing at a
    /// stale registry entry.
    fn drop_tag_from_managed(&mut self, label: &str) {
        let card_ids = self.label_manager.card_ids.clone();
        for card_id in card_ids.iter() {
            if let Some(card) = self.model.card_by_id_state(*card_id).loaded().copied() {
                if card.labels.iter().any(|t| t == label) {
                    if let Ok((_, inv)) = self
                        .ctx
                        .remove_label_from_cards_impl(label.to_string(), vec![*card_id])
                    {
                        self.resolve_after_command(inv);
                    }
                }
            }
        }
    }

    pub fn handle_manage_children(&mut self) {
        let Some(active_id) = self.selection.active_card_id else {
            return;
        };
        let Some(card) = self.model.card_by_id_state(active_id).loaded().copied() else {
            return;
        };
        let card_id = card.id;
        let card_column_id = card.column_id;

        let board_id = match self.model.column_by_id_state(card_column_id) {
            LoadState::Loaded(column) => column.board_id,
            LoadState::Missing => return,
            _ => {
                self.set_error("Column is not loaded yet");
                return;
            }
        };

        let column_ids: std::collections::HashSet<_> = match self.board_columns_view(board_id) {
            LoadState::Loaded(columns) => columns.iter().map(|c| c.id).collect(),
            _ => {
                self.set_error("Columns are not loaded yet");
                return;
            }
        };

        let Some(graph) = self.model.graph_state().loaded() else {
            self.set_error("Relationships are still loading. Try again in a moment.");
            return;
        };
        let ancestors = graph.ancestors(card_id);

        let archived_ids = self.board_archived_ids(board_id);
        let target_is_archived = archived_ids.contains(&card_id);

        let LoadState::Loaded((cards, archived)) = self.board_candidate_cards() else {
            self.set_error("Cards are not loaded yet");
            return;
        };
        let eligible_cards: Vec<_> = cards
            .iter()
            .chain(archived.iter())
            .filter(|c| column_ids.contains(&c.column_id))
            .filter(|c| c.id != card_id)
            .filter(|c| !ancestors.contains(&c.id))
            .filter(|c| target_is_archived || !archived_ids.contains(&c.id))
            .map(|c| c.id)
            .collect();

        let current_children: std::collections::HashSet<_> =
            graph.children(card_id).into_iter().collect();

        self.relationship.open_popup_list(eligible_cards.len());
        self.relationship.card_ids = eligible_cards;
        self.relationship.selected = current_children;
        self.relationship.search.clear();

        self.open_dialog(DialogMode::ManageChildren);
    }

    fn related_ids(
        &self,
        pick: impl FnOnce(&DependencyGraph, uuid::Uuid) -> Vec<uuid::Uuid>,
    ) -> Option<Vec<uuid::Uuid>> {
        let Some(active_id) = self.selection.active_card_id else {
            return Some(Vec::new());
        };
        let card = self.model.card_by_id_state(active_id).loaded().copied()?;
        let graph = self.model.graph_state().loaded()?;
        Some(pick(graph, card.id))
    }

    pub fn get_current_card_parents(&self) -> Option<Vec<uuid::Uuid>> {
        self.related_ids(|graph, id| graph.parents(id))
    }

    pub fn get_current_card_children(&self) -> Option<Vec<uuid::Uuid>> {
        self.related_ids(|graph, id| graph.children(id))
    }

    pub(crate) fn refresh_relationship_counts(&mut self) {
        let (Some(parents), Some(children)) = (
            self.get_current_card_parents(),
            self.get_current_card_children(),
        ) else {
            return;
        };
        self.relationship
            .parents_list
            .update_item_count(parents.len());
        self.relationship
            .children_list
            .update_item_count(children.len());
    }

    fn related_card_ids(&self, side: RelationSide) -> Option<Vec<uuid::Uuid>> {
        match side {
            RelationSide::Parents => self.get_current_card_parents(),
            RelationSide::Children => self.get_current_card_children(),
        }
    }

    fn list_selection(&self, side: RelationSide) -> Option<usize> {
        match side {
            RelationSide::Parents => self.relationship.parents_list.selection.get(),
            RelationSide::Children => self.relationship.children_list.selection.get(),
        }
    }

    pub(crate) fn return_to_previous_card_from_detail_history(&mut self) {
        if let Some(previous_id) = self.selection.card_navigation_history.pop() {
            // Clear-on-miss is required here: an externally archived previous
            // card must clear the active selection so Backspace doesn't strand
            // the user on a stale card. Pinned by
            // test_backspace_return_with_unknown_previous_id_clears_active_card_entirely.
            self.set_active_card_or_clear(previous_id);
            self.focus.card_focus = CardFocus::Title;
            self.refresh_relationship_counts();
        }
    }

    pub(crate) fn navigate_to_selected_parent(&mut self) {
        self.navigate_to_related_card(RelationSide::Parents);
    }

    pub(crate) fn navigate_to_selected_child(&mut self) {
        self.navigate_to_related_card(RelationSide::Children);
    }

    fn navigate_to_related_card(&mut self, side: RelationSide) {
        let Some(current_card_id) = self.selection.active_card_id else {
            return;
        };
        let Some(related) = self.related_card_ids(side) else {
            self.set_error("Relationships are still loading. Try again in a moment.");
            return;
        };
        let selected_id = self
            .list_selection(side)
            .and_then(|i| related.get(i).copied());
        // Prefer the list selection; fall back to the first related card.
        let candidates = selected_id.into_iter().chain(related.first().copied());

        for target_id in candidates {
            if self.activate_card(target_id) {
                self.selection.card_navigation_history.push(current_card_id);
                self.focus.card_focus = CardFocus::Title;
                self.refresh_relationship_counts();
                return;
            }
        }
    }

    pub fn start_delete_animations_for_card_ids(&mut self, ids: Vec<uuid::Uuid>) {
        for card_id in ids {
            self.start_delete_animation(card_id);
        }
    }

    pub fn toggle_completion_for_card_ids(&mut self, ids: Vec<uuid::Uuid>) {
        use kanban_domain::{CardStatus, CardUpdate};

        if ids.iter().any(|id| {
            let state = self.model.card_by_id_state(*id);
            state.is_not_loaded() || state.is_failed()
        }) {
            self.set_error("Cards are not loaded yet");
            return;
        }

        let updates: Vec<(uuid::Uuid, CardUpdate)> = ids
            .iter()
            .filter_map(|card_id| {
                let card = self
                    .model
                    .card_by_id_state(*card_id)
                    .loaded()
                    .copied()?
                    .clone();
                let new_status = if card.status == CardStatus::Done {
                    CardStatus::Todo
                } else {
                    CardStatus::Done
                };
                Some((
                    *card_id,
                    CardUpdate {
                        status: Some(new_status),
                        ..Default::default()
                    },
                ))
            })
            .collect();

        if !updates.is_empty() {
            match self.ctx.update_cards_impl(updates) {
                Ok((_, inv)) => self.resolve_after_command(inv),
                Err(e) => {
                    tracing::error!("Failed to toggle card completion: {}", e);
                    self.set_error(format!("Failed to toggle card completion: {}", e));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::sprint_view::SprintTaskPanel;
    use crate::app::{AppMode, BoardFocus, CardFocus, DialogMode};
    use crate::App;
    use crossterm::event::KeyCode;
    use kanban_domain::{
        CardStatus, CreateCardOptions, DerivedProjections, EntityIds, GraphOperations,
        Invalidation, KanbanOperations, LoadState, NoProjections, Snapshot,
    };

    /// Seeds a board with exactly `total_columns` columns (via `create_column`,
    /// not the TUI's default-seeding `create_board` handler) and opens it in
    /// Board Detail with the Columns panel focused.
    fn seed_board_with_columns(app: &mut App, total_columns: usize) -> uuid::Uuid {
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        for i in 0..total_columns {
            app.ctx
                .create_column(board.id, format!("Column{i:02}"), None)
                .unwrap();
        }
        app.selection.active_board_id = Some(board.id);
        // Populates `board_list` (and auto-selects the sole board), which the
        // Columns-focus up-navigation resolves the board through, mirroring
        // the main loop's per-action refresh.
        app.reload_model();
        app.prepare_frame();
        app.push_mode(AppMode::BoardDetail);
        app.focus.board_focus = BoardFocus::Columns;
        board.id
    }

    /// Seeds a board with columns at explicit `(name, position)` pairs (via
    /// `create_column`, not the TUI's default-seeding `create_board`
    /// handler) and opens it in Board Detail with the Columns panel focused.
    fn seed_board_with_named_columns(app: &mut App, columns: &[(&str, i32)]) -> uuid::Uuid {
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        for (name, position) in columns {
            app.ctx
                .create_column(board.id, (*name).to_string(), Some(*position))
                .unwrap();
        }
        app.selection.active_board_id = Some(board.id);
        app.reload_model();
        app.prepare_frame();
        app.push_mode(AppMode::BoardDetail);
        app.focus.board_focus = BoardFocus::Columns;
        board.id
    }

    fn reload_snapshot(app: &mut App) {
        let snap = Snapshot {
            archived_boards: Vec::new(),
            boards: app.ctx.data_store().list_boards().unwrap(),
            columns: app.ctx.data_store().list_all_columns().unwrap(),
            cards: app.ctx.data_store().list_all_cards().unwrap(),
            archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
            sprints: app.ctx.data_store().list_all_sprints().unwrap(),
            labels: app.ctx.data_store().list_labels().unwrap(),
            graph: app.ctx.data_store().get_graph().unwrap(),
            prefixes: Vec::new(),
        };
        app.load_snapshot(snap);
    }

    fn seed_chain(app: &mut App, titles: &[&str]) -> Vec<uuid::Uuid> {
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        let column = app
            .ctx
            .create_column(board.id, "TODO".into(), None)
            .unwrap();
        let mut ids = Vec::new();
        for t in titles {
            let card = app
                .ctx
                .create_card(
                    board.id,
                    column.id,
                    (*t).into(),
                    CreateCardOptions::default(),
                )
                .unwrap();
            ids.push(card.id);
        }
        for w in ids.windows(2) {
            app.ctx.attach_child(w[0], w[1]).unwrap();
        }
        reload_snapshot(app);
        ids
    }

    fn seed_sprint_with_card(app: &mut App, title: &str) -> uuid::Uuid {
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        let column = app
            .ctx
            .create_column(board.id, "TODO".into(), None)
            .unwrap();
        let sprint = app.ctx.create_sprint(board.id, None, None).unwrap();
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                title.into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        app.ctx.assign_card_to_sprint(card.id, sprint.id).unwrap();
        reload_snapshot(app);
        app.populate_sprint_task_lists(sprint.id);
        app.sprint_view.panel = SprintTaskPanel::Uncompleted;
        app.sprint_view
            .uncompleted_component
            .update_cards(vec![card.id]);
        app.sprint_view
            .uncompleted_component
            .set_selected_index(Some(0));
        card.id
    }

    #[test]
    fn test_navigate_to_selected_parent_updates_active_card_id_so_detail_view_reloads() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let parent_id = ids[0];
        let child_id = ids[1];

        app.selection.active_card_id = Some(child_id);
        app.focus.card_focus = CardFocus::Parents;
        app.relationship.parents_list.update_item_count(1);
        app.relationship.parents_list.selection.set(Some(0));

        app.navigate_to_selected_parent();

        assert_eq!(
            app.selection.active_card_id,
            Some(parent_id),
            "active_card.id() must be updated to the parent so the detail view rerenders against the parent card"
        );
        assert_eq!(
            app.get_card_for_detail_view()
                .expect("detail must resolve")
                .id,
            parent_id,
            "get_card_for_detail_view() must return the parent after Enter on a parent entry"
        );
    }

    #[test]
    fn test_navigate_to_selected_child_updates_active_card_id_so_detail_view_reloads() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let parent_id = ids[0];
        let child_id = ids[1];

        app.selection.active_card_id = Some(parent_id);
        app.focus.card_focus = CardFocus::Children;
        app.relationship.children_list.update_item_count(1);
        app.relationship.children_list.selection.set(Some(0));

        app.navigate_to_selected_child();

        assert_eq!(app.selection.active_card_id, Some(child_id));
        assert_eq!(
            app.get_card_for_detail_view()
                .expect("detail must resolve")
                .id,
            child_id
        );
    }

    #[test]
    fn test_backspace_return_from_detail_history_updates_active_card_id() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["A", "B", "C"]);
        let b_id = ids[1];
        let c_id = ids[2];

        app.selection.active_card_id = Some(c_id);
        app.selection.card_navigation_history.push(b_id);
        app.focus.card_focus = CardFocus::Parents;

        app.return_to_previous_card_from_detail_history();

        assert_eq!(
            app.selection.active_card_id,
            Some(b_id),
            "Backspace return must update active_card to the previous card"
        );
        assert_eq!(
            app.get_card_for_detail_view()
                .expect("detail must resolve")
                .id,
            b_id
        );
    }

    #[test]
    fn test_sprint_detail_enter_on_card_sets_active_card_id_so_detail_view_resolves() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");

        app.handle_sprint_detail_key(KeyCode::Enter);

        assert_eq!(
            app.selection.active_card_id,
            Some(card_id),
            "Enter on a sprint-detail card row must set active_card so the detail view can resolve the card"
        );
        assert_eq!(
            app.get_card_for_detail_view()
                .expect("detail must resolve")
                .id,
            card_id
        );
    }

    #[test]
    fn test_sprint_detail_e_on_card_sets_active_card_id_so_detail_view_resolves() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");

        app.handle_sprint_detail_key(KeyCode::Char('e'));

        assert_eq!(
            app.selection.active_card_id,
            Some(card_id),
            "'e' on a sprint-detail card row must set active_card so the detail view can resolve the card"
        );
        assert_eq!(
            app.get_card_for_detail_view()
                .expect("detail must resolve")
                .id,
            card_id
        );
    }

    #[test]
    fn test_sprint_detail_s_on_card_opens_assign_to_sprint_dialog() {
        use crate::app::{AppMode, DialogMode};
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");
        // Real navigation into SprintDetail always sets active_board_id first
        // (detail_view_handlers.rs's activate-sprint flow); mirror that here.
        let board_id = app.model.boards_state().loaded_or_empty()[0].id;
        app.selection.active_board_id = Some(board_id);
        // A second sprint on the same board so the picker has something to
        // assign to (the dialog only opens when sprint_count > 0).
        app.ctx.create_sprint(board_id, None, None).unwrap();
        reload_snapshot(&mut app);
        app.sprint_view
            .uncompleted_component
            .update_cards(vec![card_id]);
        app.sprint_view
            .uncompleted_component
            .set_selected_index(Some(0));

        app.handle_sprint_detail_key(KeyCode::Char('s'));

        assert_eq!(
            app.mode,
            AppMode::Dialog(DialogMode::AssignCardToSprint),
            "'s' on a sprint-detail card row must open the assign-to-sprint picker"
        );
        assert_eq!(
            app.selection.active_card_id,
            Some(card_id),
            "'s' must activate the selected card so the picker acts on it"
        );
    }

    #[test]
    fn test_sprint_detail_s_on_completed_panel_targets_its_own_selection() {
        use crate::app::sprint_view::SprintTaskPanel;
        use crate::app::{AppMode, DialogMode};
        let mut app = App::test_default();
        let uncompleted_id = seed_sprint_with_card(&mut app, "task");
        let board_id = app.model.boards_state().loaded_or_empty()[0].id;
        app.selection.active_board_id = Some(board_id);
        app.ctx.create_sprint(board_id, None, None).unwrap();

        // A second card, placed only in the Completed panel, distinct from the
        // Uncompleted panel's card set up by seed_sprint_with_card.
        let column_id = app.model.board_columns_state(board_id).loaded().unwrap()[0].id;
        let completed_card = app
            .ctx
            .create_card(
                board_id,
                column_id,
                "done task".into(),
                kanban_domain::CreateCardOptions::default(),
            )
            .unwrap();
        reload_snapshot(&mut app);
        app.sprint_view.panel = SprintTaskPanel::Completed;
        app.sprint_view
            .completed_component
            .update_cards(vec![completed_card.id]);
        app.sprint_view
            .completed_component
            .set_selected_index(Some(0));

        app.handle_sprint_detail_key(KeyCode::Char('s'));

        assert_eq!(
            app.mode,
            AppMode::Dialog(DialogMode::AssignCardToSprint),
            "'s' on the Completed panel must open the picker for its own selection"
        );
        assert_eq!(
            app.selection.active_card_id,
            Some(completed_card.id),
            "'s' must target the Completed panel's selected card, not the Uncompleted panel's"
        );
        let _ = uncompleted_id;
    }

    // The clipboard write itself is not asserted: on a headless CI runner with
    // no display server, `arboard::Clipboard::new()` fails identically
    // regardless of which string was being copied, so the resulting error
    // banner can't distinguish branch-name from git-checkout-command content.
    // These tests instead prove the dead-key bug is fixed: the key resolves
    // the highlighted card and actually reaches the copy call (observable via
    // a banner appearing at all), which a no-op key never would.
    #[test]
    fn test_sprint_detail_y_on_card_reaches_copy_branch_name() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");
        app.selection.active_board_id = Some(app.model.boards_state().loaded_or_empty()[0].id);

        app.handle_sprint_detail_key(KeyCode::Char('y'));

        assert_eq!(
            app.selection.active_card_id,
            Some(card_id),
            "'y' must activate the selected card before copying"
        );
        assert!(
            app.ui_state.banner.is_some(),
            "'y' must reach the copy call (observable via a result banner), not be a no-op"
        );
    }

    #[test]
    fn test_sprint_detail_shift_y_on_card_reaches_copy_git_checkout_command() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");
        app.selection.active_board_id = Some(app.model.boards_state().loaded_or_empty()[0].id);

        app.handle_sprint_detail_key(KeyCode::Char('Y'));

        assert_eq!(
            app.selection.active_card_id,
            Some(card_id),
            "'Y' must activate the selected card before copying"
        );
        assert!(
            app.ui_state.banner.is_some(),
            "'Y' must reach the copy call (observable via a result banner), not be a no-op"
        );
    }

    #[test]
    fn test_navigate_to_selected_parent_falls_back_to_first_parent_when_no_list_selection() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let parent_id = ids[0];
        let child_id = ids[1];

        app.selection.active_card_id = Some(child_id);
        app.focus.card_focus = CardFocus::Parents;
        app.relationship.parents_list.update_item_count(1);
        // Deliberately no parents_list.selection.set(...) — exercise the fallback path.

        app.navigate_to_selected_parent();

        assert_eq!(
            app.selection.active_card_id,
            Some(parent_id),
            "with no list selection, Enter on Parents must fall back to navigating to the first parent"
        );
    }

    #[test]
    fn test_navigate_to_selected_child_falls_back_to_first_child_when_no_list_selection() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let parent_id = ids[0];
        let child_id = ids[1];

        app.selection.active_card_id = Some(parent_id);
        app.focus.card_focus = CardFocus::Children;
        app.relationship.children_list.update_item_count(1);
        // Deliberately no children_list.selection.set(...).

        app.navigate_to_selected_child();

        assert_eq!(
            app.selection.active_card_id,
            Some(child_id),
            "with no list selection, Enter on Children must fall back to navigating to the first child"
        );
    }

    #[test]
    fn test_backspace_return_with_unknown_previous_id_clears_active_card_entirely() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["A", "B"]);
        let b_id = ids[1];
        let unknown_id = uuid::Uuid::new_v4();

        app.selection.active_card_id = Some(b_id);
        app.selection.card_navigation_history.push(unknown_id);

        app.return_to_previous_card_from_detail_history();

        assert!(
            app.selection.active_card_id.is_none(),
            "when previous_id no longer resolves to a card in the model, active_card must be cleared"
        );
        assert!(
            app.get_card_for_detail_view().is_none(),
            "detail view must resolve to None when active_card was cleared by an unknown-id recovery"
        );
    }

    use crate::test_helpers::{load_with_card_order, setup_reload_resort_fixture};

    #[test]
    fn test_return_to_previous_card_after_reload_resort_returns_to_originally_visited_card() {
        let mut app = App::test_default();
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        let column = app
            .ctx
            .create_column(board.id, "Todo".into(), None)
            .unwrap();
        let a = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "A".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        let p = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "P".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        let b = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "B".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        let c = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "C".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        let d = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "D".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        app.ctx.attach_child(a.id, d.id).unwrap();

        load_with_card_order(&mut app, &[a.id, p.id, b.id, c.id, d.id]);
        app.selection.active_card_id = Some(a.id);
        app.selection.active_board_id = app
            .model
            .boards_state()
            .loaded_or_empty()
            .first()
            .map(|b| b.id);

        app.focus.card_focus = CardFocus::Children;
        app.relationship.children_list.update_item_count(1);
        app.relationship.children_list.selection.set(Some(0));
        app.navigate_to_selected_child();
        assert_eq!(
            app.selection.active_card_id,
            Some(d.id),
            "precondition: navigate_to_selected_child must have set active_card to D"
        );

        load_with_card_order(&mut app, &[p.id, b.id, a.id, c.id, d.id]);

        app.return_to_previous_card_from_detail_history();

        assert_eq!(
            app.selection.active_card_id,
            Some(a.id),
            "backspace must return to A (originally visited, by id) — not whatever card now sits at A's old slot after the external reload re-ordered cards()"
        );
    }

    #[test]
    fn test_get_current_card_parents_after_reload_resort_returns_originally_selected_card_parents()
    {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        let parents = app.get_current_card_parents();

        assert_eq!(
            parents,
            Some(vec![fx.p_id]),
            "after reload-resort, parents of the active card (A) must be returned by id; resolving by stale index would return parents of the wrong card"
        );
    }

    #[test]
    fn test_get_current_card_children_after_reload_resort_returns_originally_selected_card_children(
    ) {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        let children = app.get_current_card_children();

        assert_eq!(
            children,
            Some(vec![fx.d_id]),
            "after reload-resort, children of the active card (A) must be returned by id; resolving by stale index would return children of the wrong card"
        );
    }

    #[test]
    fn test_get_current_card_parents_with_a_not_loaded_graph_returns_none() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        assert_eq!(app.get_current_card_parents(), Some(vec![fx.p_id]));

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::default().with_graph()));

        assert_eq!(
            app.get_current_card_parents(),
            None,
            "a NotLoaded graph tier must be reported as a tier gap, not as zero parents"
        );
    }

    #[test]
    fn test_get_current_card_children_with_a_not_loaded_graph_returns_none() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        assert_eq!(app.get_current_card_children(), Some(vec![fx.d_id]));

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::default().with_graph()));

        assert_eq!(
            app.get_current_card_children(),
            None,
            "a NotLoaded graph tier must be reported as a tier gap, not as zero children"
        );
    }

    #[test]
    fn test_get_current_card_parents_with_a_not_loaded_card_body_returns_none() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        assert_eq!(app.get_current_card_parents(), Some(vec![fx.p_id]));

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::cards([fx.a_id])));

        assert_eq!(
            app.get_current_card_parents(),
            None,
            "a NotLoaded card body must be reported as a tier gap, not as zero parents"
        );
    }

    #[test]
    fn test_get_current_card_children_with_a_failed_card_body_returns_none() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        assert_eq!(app.get_current_card_children(), Some(vec![fx.d_id]));

        let changed = app.model.apply_resolved(kanban_domain::Resolved {
            cards: kanban_domain::resolved::Collection {
                by_id: [(
                    fx.a_id,
                    LoadState::Failed(std::sync::Arc::new(
                        kanban_domain::KanbanError::unsupported("boom"),
                    )),
                )]
                .into(),
                ..Default::default()
            },
            ..Default::default()
        });
        app.controller.resync(&app.model, changed);

        assert_eq!(
            app.get_current_card_children(),
            None,
            "a Failed card body must be reported as a tier gap, not as zero children"
        );
    }

    #[test]
    fn test_get_current_card_parents_with_a_missing_card_body_returns_none() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        assert_eq!(app.get_current_card_parents(), Some(vec![fx.p_id]));

        let changed = app.model.apply_resolved(kanban_domain::Resolved {
            cards: kanban_domain::resolved::Collection {
                by_id: [(fx.a_id, LoadState::Missing)].into(),
                ..Default::default()
            },
            ..Default::default()
        });
        app.controller.resync(&app.model, changed);

        assert_eq!(
            app.get_current_card_parents(),
            None,
            "a Missing card body is unknowable, not known-empty"
        );
    }

    #[test]
    fn test_get_current_card_parents_with_no_active_card_returns_empty() {
        let mut app = App::test_default();
        let _fx = setup_reload_resort_fixture(&mut app);
        app.selection.active_card_id = None;

        assert_eq!(
            app.get_current_card_parents(),
            Some(Vec::new()),
            "no active card is a real empty state, distinct from a not-loaded tier"
        );
    }

    #[test]
    fn test_refresh_relationship_counts_with_a_not_loaded_graph_leaves_the_list_counts_untouched() {
        let mut app = App::test_default();
        let _fx = setup_reload_resort_fixture(&mut app);

        app.refresh_relationship_counts();
        assert_eq!(app.relationship.parents_list.selection.get(), Some(0));
        assert_eq!(app.relationship.children_list.selection.get(), Some(0));

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::default().with_graph()));

        app.refresh_relationship_counts();

        assert_eq!(
            app.relationship.parents_list.selection.get(),
            Some(0),
            "a cold graph tier must not clear an already-populated parents selection"
        );
        assert_eq!(
            app.relationship.children_list.selection.get(),
            Some(0),
            "a cold graph tier must not clear an already-populated children selection"
        );
    }

    #[test]
    fn test_navigate_to_selected_parent_with_a_not_loaded_graph_banners_instead_of_silently_doing_nothing(
    ) {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);
        app.focus.card_focus = CardFocus::Parents;
        app.relationship.parents_list.update_item_count(1);
        app.relationship.parents_list.selection.set(Some(0));

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::default().with_graph()));

        app.navigate_to_selected_parent();

        assert_eq!(
            app.selection.active_card_id,
            Some(fx.a_id),
            "a cold graph tier must not change the active card"
        );
        let banner = app
            .ui_state
            .banner
            .as_ref()
            .expect("a cold graph tier must banner rather than silently do nothing");
        let message = banner.message.to_lowercase();
        assert!(
            message.contains("loading") || message.contains("not loaded"),
            "banner should explain the graph tier is not loaded, got: {}",
            banner.message
        );
    }

    #[test]
    fn test_handle_selection_activate_into_card_detail_with_a_cold_graph_counts_the_children() {
        use crate::app::Focus;

        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);
        app.selection.active_card_id = None;
        app.mode = AppMode::Normal;
        app.focus.active = Focus::Cards;
        app.prepare_frame();
        {
            let list = app
                .view
                .strategy
                .get_active_task_list_mut()
                .expect("active task list");
            let idx = list
                .cards
                .iter()
                .position(|&id| id == fx.a_id)
                .expect("card A present in active task list");
            list.set_selected_index(Some(idx));
        }

        let _ = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::default().with_graph()));

        app.handle_selection_activate();

        assert_eq!(app.mode, AppMode::CardDetail);
        assert_eq!(
            app.relationship.children_list.selection.get(),
            Some(0),
            "the mode-transition populate must warm the graph before the counts are snapshotted"
        );
    }

    #[test]
    fn test_handle_manage_parents_after_reload_resort_uses_originally_selected_card() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        app.handle_manage_parents();

        assert!(
            app.relationship.selected.contains(&fx.p_id),
            "manage_parents must mark P as a current parent of A — selection must be built from the active card's id, not from a stale index that resolves to a different card"
        );
        assert!(
            app.relationship.card_ids.contains(&fx.p_id),
            "manage_parents eligibility must include P as a candidate parent of A — built for A by id, not for the wrong card at A's stale index"
        );
    }

    #[test]
    fn test_handle_manage_children_after_reload_resort_uses_originally_selected_card() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        app.handle_manage_children();

        assert!(
            app.relationship.selected.contains(&fx.d_id),
            "manage_children must mark D as a current child of A — selection must be built from the active card's id, not from a stale index that resolves to a different card"
        );
        assert!(
            !app.relationship.card_ids.contains(&fx.p_id),
            "manage_children eligibility must exclude P as A's ancestor — built for A by id, not for the wrong card at A's stale index"
        );
    }

    #[test]
    fn test_get_card_for_detail_view_after_reload_resort_returns_originally_selected_card() {
        let mut app = App::test_default();
        let fx = setup_reload_resort_fixture(&mut app);

        let card = app
            .get_card_for_detail_view()
            .expect("detail view must resolve when active card is set");

        assert_eq!(
            card.id, fx.a_id,
            "get_card_for_detail_view must return the originally selected card (A) by id, not the card now at A's stale index"
        );
    }

    #[test]
    fn test_column_list_navigate_down_advances_selection_and_clamps_at_last_column() {
        let mut app = App::test_default();
        seed_board_with_columns(&mut app, 3);
        app.dialog_input.column_list.update_item_count(3);
        app.dialog_input.column_list.set_selected_index(Some(0));

        app.handle_board_detail_navigation_key(KeyCode::Char('j'));
        assert_eq!(app.dialog_input.column_list.get_selected_index(), Some(1));

        app.handle_board_detail_navigation_key(KeyCode::Char('j'));
        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(2),
            "should advance to the last column"
        );
        assert_eq!(
            app.focus.board_focus,
            BoardFocus::Columns,
            "focus stays on Columns while there is still a next column"
        );

        // One more 'j' at the last column exits Columns focus forward,
        // matching the pre-migration cross-panel cycling behavior; the
        // selection itself must not have advanced past the last column.
        app.handle_board_detail_navigation_key(KeyCode::Char('j'));
        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(2),
            "selection must not overshoot the last column"
        );
        assert_eq!(app.focus.board_focus, BoardFocus::Name);
    }

    #[test]
    fn test_column_list_navigate_up_at_first_column_exits_to_sprints_focus() {
        let mut app = App::test_default();
        let board_id = seed_board_with_columns(&mut app, 3);
        app.ctx.create_sprint(board_id, None, None).unwrap();
        app.ctx.create_sprint(board_id, None, None).unwrap();
        app.reload_model();
        app.prepare_frame();

        app.dialog_input.column_list.update_item_count(3);
        app.dialog_input.column_list.set_selected_index(Some(0));

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(
            app.focus.board_focus,
            BoardFocus::Sprints,
            "up at the first column must exit to the Sprints panel, not stay on Columns"
        );
        assert_eq!(
            app.selection.sprint.get(),
            Some(1),
            "focus-exit must land on the last sprint (count - 1)"
        );
    }

    #[test]
    fn test_column_list_navigate_up_at_first_column_with_no_sprints_lands_on_sprints_section() {
        let mut app = App::test_default();
        let _board_id = seed_board_with_columns(&mut app, 3);
        app.prepare_frame();

        app.dialog_input.column_list.update_item_count(3);
        app.dialog_input.column_list.set_selected_index(Some(0));

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(
            app.focus.board_focus,
            BoardFocus::Sprints,
            "up at the first column of a board with no sprints must focus the Sprints section, not skip it to Settings"
        );
        assert_eq!(
            app.selection.sprint.get(),
            Some(0),
            "landing on the empty Sprints section mirrors down-navigation entry at index 0"
        );
    }

    #[test]
    fn test_board_detail_k_from_columns_counts_the_open_boards_columns_not_the_highlighted_ones() {
        let mut app = App::test_default();
        let board_a = app.ctx.create_board("A".into(), None).unwrap();
        for i in 0..3 {
            app.ctx
                .create_column(board_a.id, format!("A{i:02}"), None)
                .unwrap();
        }
        let board_b = app.ctx.create_board("B".into(), None).unwrap();
        app.ctx
            .create_column(board_b.id, "B00".into(), None)
            .unwrap();

        app.selection.active_board_id = Some(board_a.id);
        load_with_card_order(&mut app, &[]);
        app.prepare_frame();

        app.board_list.select_board(board_b.id);
        app.push_mode(AppMode::BoardDetail);
        app.focus.board_focus = BoardFocus::Columns;
        app.dialog_input.column_list.update_item_count(3);
        app.dialog_input.column_list.set_selected_index(Some(2));

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(1),
            "up-navigation must count board A's (the board in context) 3 columns, not board B's highlighted 1"
        );
        assert_eq!(app.focus.board_focus, BoardFocus::Columns);
        assert_no_banner(&app);
    }

    #[test]
    fn test_column_list_scroll_offset_keeps_selected_column_visible_after_migration() {
        use ratatui::{backend::TestBackend, Terminal};

        let mut app = App::test_default();
        seed_board_with_columns(&mut app, 10);
        app.dialog_input.column_list.update_item_count(10);
        app.dialog_input.column_list.set_selected_index(Some(0));

        for _ in 0..9 {
            app.handle_board_detail_navigation_key(KeyCode::Char('j'));
        }
        assert_eq!(app.dialog_input.column_list.get_selected_index(), Some(9));

        let backend = TestBackend::new(80, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| crate::ui::render(&mut app, frame))
            .unwrap();

        let buffer = terminal.backend().buffer().clone();
        let mut rendered = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                rendered.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
            }
            rendered.push('\n');
        }

        assert!(
            rendered.contains("Column09"),
            "the selected last column must be visible after scrolling, got:\n{rendered}"
        );
        assert!(
            !rendered.contains("Column00"),
            "the first column should have scrolled off-screen, got:\n{rendered}"
        );
    }

    #[test]
    fn test_move_column_up_and_down_still_operate_after_migration() {
        let mut app = App::test_default();
        let board_id = seed_board_with_columns(&mut app, 3);
        app.dialog_input.column_list.update_item_count(3);
        app.dialog_input.column_list.set_selected_index(Some(0));

        app.handle_move_column_down();
        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(1),
            "moving a column down should follow it with the selection"
        );

        let columns_after_down = app
            .ctx
            .data_store()
            .list_columns_by_board(board_id)
            .unwrap();
        let mut positions: Vec<_> = columns_after_down
            .iter()
            .map(|c| (c.name.clone(), c.position))
            .collect();
        positions.sort_by_key(|(_, pos)| *pos);
        assert_eq!(
            positions[0].0, "Column01",
            "Column01 must have swapped into position 0"
        );
        assert_eq!(
            positions[1].0, "Column00",
            "Column00 must have swapped into position 1"
        );

        app.prepare_frame();

        app.handle_move_column_up();
        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(0),
            "moving the column back up should follow it with the selection"
        );

        let columns_after_up = app
            .ctx
            .data_store()
            .list_columns_by_board(board_id)
            .unwrap();
        let mut positions: Vec<_> = columns_after_up
            .iter()
            .map(|c| (c.name.clone(), c.position))
            .collect();
        positions.sort_by_key(|(_, pos)| *pos);
        assert_eq!(
            positions[0].0, "Column00",
            "Column00 must have swapped back into position 0"
        );
        assert_eq!(
            positions[1].0, "Column01",
            "Column01 must have swapped back into position 1"
        );
    }

    #[test]
    fn test_column_search_filters_to_matching_names_case_insensitively() {
        let mut app = App::test_default();
        let board_id = seed_board_with_named_columns(
            &mut app,
            &[
                ("Todo", 0),
                ("In Progress", 1),
                ("TODO Later", 2),
                ("Done", 3),
            ],
        );
        app.filter.column_search.activate();
        for c in "todo".chars() {
            app.filter.column_search.input.insert_char(c);
        }

        let visible = app
            .visible_board_columns(board_id)
            .loaded_or_empty()
            .to_vec();

        assert_eq!(
            visible.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            vec!["Todo", "TODO Later"],
            "column search must match case-insensitively on a name substring"
        );
    }

    #[test]
    fn test_column_search_empty_query_shows_all_columns_in_position_order() {
        let mut app = App::test_default();
        let board_id = seed_board_with_named_columns(
            &mut app,
            &[
                ("Todo", 0),
                ("In Progress", 1),
                ("TODO Later", 2),
                ("Done", 3),
            ],
        );
        app.filter.column_search.activate();

        let visible = app
            .visible_board_columns(board_id)
            .loaded_or_empty()
            .to_vec();

        assert_eq!(
            visible.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            vec!["Todo", "In Progress", "TODO Later", "Done"],
            "an empty query must show every column, in position order"
        );
    }

    #[test]
    fn test_column_search_preserves_position_order_not_alphabetical() {
        let mut app = App::test_default();
        let board_id = seed_board_with_named_columns(&mut app, &[("Zeta", 0), ("Alpha", 1)]);
        app.filter.column_search.activate();
        app.filter.column_search.input.insert_char('a');

        let visible = app
            .visible_board_columns(board_id)
            .loaded_or_empty()
            .to_vec();

        assert_eq!(
            visible.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            vec!["Zeta", "Alpha"],
            "search must filter without resorting -- position order must win over alphabetical"
        );
    }

    #[test]
    fn test_column_search_does_not_affect_card_search_state() {
        let mut app = App::test_default();
        seed_board_with_named_columns(&mut app, &[("Todo", 0)]);

        app.filter.search.activate();
        for c in "card query".chars() {
            app.filter.search.input.insert_char(c);
        }

        app.handle_board_detail_navigation_key(KeyCode::Char('/'));
        for c in "col query".chars() {
            app.filter.column_search.input.insert_char(c);
        }

        assert_eq!(app.filter.search.query(), "card query");
        assert_eq!(app.filter.column_search.query(), "col query");
        assert!(
            app.filter.column_search.is_active,
            "activating column search via '/' on the Columns panel must set is_active"
        );
    }

    #[test]
    fn test_slash_key_in_columns_focus_activates_column_search() {
        let mut app = App::test_default();
        seed_board_with_named_columns(&mut app, &[("Todo", 0), ("Doing", 1)]);

        app.handle_board_detail_navigation_key(KeyCode::Char('/'));

        assert!(app.filter.column_search.is_active);
        assert_eq!(app.mode, AppMode::Search);
    }

    #[test]
    fn test_slash_key_outside_columns_focus_does_not_activate_column_search() {
        let mut app = App::test_default();
        seed_board_with_named_columns(&mut app, &[("Todo", 0)]);
        app.focus.board_focus = BoardFocus::Name;

        app.handle_board_detail_navigation_key(KeyCode::Char('/'));

        assert!(!app.filter.column_search.is_active);
        assert_eq!(app.mode, AppMode::BoardDetail);
    }

    #[test]
    fn test_escape_in_board_detail_clears_the_column_search_before_leaving_the_view() {
        let mut app = App::test_default();
        seed_board_with_named_columns(&mut app, &[("Todo", 0), ("Doing", 1)]);

        app.handle_board_detail_navigation_key(KeyCode::Char('/'));
        app.handle_search_mode(KeyCode::Char('t'));
        app.handle_search_mode(KeyCode::Enter);

        app.handle_board_detail_navigation_key(KeyCode::Esc);

        assert!(!app.filter.column_search.is_active);
        assert!(app.filter.column_search.query().is_empty());
        assert_eq!(app.mode, AppMode::BoardDetail);
        assert_eq!(app.focus.board_focus, BoardFocus::Columns);
    }

    #[test]
    fn test_escape_in_board_detail_without_a_column_search_still_leaves_the_view() {
        let mut app = App::test_default();
        seed_board_with_named_columns(&mut app, &[("Todo", 0)]);

        app.handle_board_detail_navigation_key(KeyCode::Esc);

        assert_ne!(app.mode, AppMode::BoardDetail);
        assert_eq!(app.focus.board_focus, BoardFocus::Name);
    }

    #[test]
    fn test_rename_column_key_resolves_correct_column_when_search_filters_list() {
        let mut app = App::test_default();
        seed_board_with_named_columns(
            &mut app,
            &[
                ("Todo", 0),
                ("In Progress", 1),
                ("TODO Later", 2),
                ("Done", 3),
            ],
        );
        app.filter.column_search.activate();
        for c in "todo".chars() {
            app.filter.column_search.input.insert_char(c);
        }
        app.dialog_input.column_list.update_item_count(2);
        app.dialog_input.column_list.set_selected_index(Some(1));

        app.handle_rename_column_key();

        assert_eq!(
            app.input.as_str(),
            "TODO Later",
            "renaming while filtered must resolve the filtered list's index, not the unfiltered board order"
        );
    }

    #[test]
    fn test_sprint_detail_opens_the_sprint_the_user_selected_in_the_panel() {
        let mut app = App::test_default();
        let beta = app.ctx.create_board("Beta".into(), None).unwrap();
        app.ctx
            .create_column(beta.id, "Todo".into(), Some(0))
            .unwrap();
        app.ctx
            .create_sprint(beta.id, None, Some("B1".into()))
            .unwrap();
        app.ctx
            .create_sprint(beta.id, None, Some("B2".into()))
            .unwrap();

        let alpha = app.ctx.create_board("Alpha".into(), None).unwrap();
        app.ctx
            .create_column(alpha.id, "Todo".into(), Some(0))
            .unwrap();
        app.ctx
            .create_sprint(alpha.id, None, Some("A1".into()))
            .unwrap();
        let a2 = app
            .ctx
            .create_sprint(alpha.id, None, Some("A2".into()))
            .unwrap();

        app.selection.active_board_id = Some(alpha.id);
        app.reload_model();
        app.prepare_frame();
        app.push_mode(AppMode::BoardDetail);
        app.focus.board_focus = BoardFocus::Sprints;
        app.selection.sprint.set(Some(1));

        app.handle_board_detail_navigation_key(KeyCode::Enter);

        assert_eq!(app.selection.active_sprint_id, Some(a2.id));
        assert_eq!(app.selection.active_board_id, Some(alpha.id));
        assert_eq!(app.mode, AppMode::SprintDetail);
    }

    fn assert_error_banner(app: &App, expected_message: &str) {
        let banner = app
            .ui_state
            .banner
            .as_ref()
            .expect("expected an error banner to be set");
        assert_eq!(banner.variant, crate::components::BannerVariant::Error);
        assert_eq!(banner.message, expected_message);
    }

    fn assert_no_banner(app: &App) {
        assert!(
            app.ui_state.banner.is_none(),
            "expected no banner, got {:?}",
            app.ui_state.banner
        );
    }

    #[test]
    fn test_handle_board_detail_navigation_key_declines_column_navigation_when_columns_not_loaded()
    {
        use kanban_domain::{Board, LoadState, Resolved};
        let mut app = App::test_default();
        let board = Board::new("Board", None::<String>);
        let board_id = board.id;
        let changed = app.model.apply_resolved(Resolved {
            boards: kanban_domain::resolved::Collection {
                all: LoadState::Loaded(vec![board]),
                ..Default::default()
            },
            sprints: kanban_domain::resolved::Collection {
                by_parent: [(board_id, LoadState::Loaded(Vec::new()))].into(),
                ..Default::default()
            },
            ..Default::default()
        });
        NoProjections.resync(&app.model, changed);
        app.selection.active_board_id = Some(board_id);
        app.focus.board_focus = BoardFocus::Sprints;

        app.handle_board_detail_navigation_key(KeyCode::Char('j'));

        assert_eq!(app.focus.board_focus, BoardFocus::Sprints);
        assert_error_banner(&app, "Columns are not loaded yet");
    }

    #[test]
    fn test_handle_board_detail_navigation_key_still_navigates_columns_when_loaded() {
        let mut app = App::test_default();
        seed_board_with_columns(&mut app, 1);
        app.focus.board_focus = BoardFocus::Sprints;

        app.handle_board_detail_navigation_key(KeyCode::Char('j'));

        assert_eq!(app.focus.board_focus, BoardFocus::Columns);
        assert_no_banner(&app);
        assert_eq!(app.dialog_input.column_list.get_selected_index(), Some(0));
    }

    #[test]
    fn test_handle_board_detail_navigation_key_up_falls_back_to_settings_when_no_board_selected() {
        let mut app = App::test_default();
        app.focus.board_focus = BoardFocus::Columns;

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(app.focus.board_focus, BoardFocus::Settings);
        assert_no_banner(&app);
    }

    #[test]
    fn test_handle_assign_sprint_shortcut_declines_when_sprints_not_loaded() {
        use kanban_domain::{Board, Card, Column, LoadState, Model, ModelLoadStates};
        let mut app = App::test_default();
        let board = Board::new("Board", None::<String>);
        let board_id = board.id;
        let column = Column::new(board_id, "Todo", 0);
        let card = Card::new(board_id, column.id, "Card", 0);
        let card_id = card.id;
        app.model = Model::with_load_states(ModelLoadStates {
            boards: LoadState::Loaded(vec![board]),
            ..Default::default()
        });
        let _ = card;
        app.selection.active_board_id = Some(board_id);
        app.selection.active_card_id = Some(card_id);

        app.handle_assign_sprint_shortcut();

        assert!(!matches!(
            app.mode,
            AppMode::Dialog(DialogMode::AssignCardToSprint)
        ));
        assert_error_banner(&app, "Sprints are not loaded yet");
    }

    #[test]
    fn test_handle_assign_sprint_shortcut_still_opens_when_sprints_loaded() {
        let mut app = App::test_default();
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        let column = app
            .ctx
            .create_column(board.id, "Todo".into(), None)
            .unwrap();
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "Card".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        app.ctx.create_sprint(board.id, None, None).unwrap();
        app.selection.active_board_id = Some(board.id);
        app.selection.active_card_id = Some(card.id);
        app.reload_model();
        app.prepare_frame();

        app.handle_assign_sprint_shortcut();

        assert!(matches!(
            app.mode,
            AppMode::Dialog(DialogMode::AssignCardToSprint)
        ));
        assert_no_banner(&app);
    }

    #[test]
    fn test_detail_assign_sprint_preselects_the_cards_current_sprint() {
        // KAN-1822: the card list is loaded but the card detail was never
        // fetched (the card lives only in the scoped column tier, not the
        // per-id tier). The `a` shortcut must still preselect the card's
        // current sprint.
        let mut app = App::test_default();
        let board = app.ctx.create_board("Board".into(), None).unwrap();
        let column = app
            .ctx
            .create_column(board.id, "Todo".into(), None)
            .unwrap();
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                "Card".into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        let sprint = app.ctx.create_sprint(board.id, None, None).unwrap();
        app.ctx.activate_sprint(sprint.id, Some(7)).unwrap();
        app.ctx.assign_card_to_sprint(card.id, sprint.id).unwrap();
        app.selection.active_board_id = Some(board.id);
        app.selection.active_card_id = Some(card.id);
        app.reload_model();
        app.prepare_frame();

        // The card is resolvable only through the scoped-tier fallback.
        assert!(
            app.model.card_id_status(card.id).is_not_loaded(),
            "test precondition: the card must NOT be in the per-id tier"
        );

        app.handle_assign_sprint_shortcut();

        assert!(matches!(
            app.mode,
            AppMode::Dialog(DialogMode::AssignCardToSprint)
        ));
        assert_eq!(
            app.dialog_input.assign_sprint_picker.cursor_sprint_id(),
            Some(sprint.id),
            "the picker must open with the card's current sprint preselected"
        );
        assert_no_banner(&app);
    }

    fn invalidate_cards_tier(app: &mut App) {
        let changed = app
            .model
            .invalidate(Invalidation::Entities(EntityIds::cards([
                uuid::Uuid::new_v4(),
            ])));
        app.controller.resync(&app.model, changed);
    }

    fn pin_card_by_id(app: &mut App, card_id: uuid::Uuid) {
        let card = app.ctx.get_card(card_id).unwrap().unwrap();
        let changed = app.model.apply_resolved(kanban_domain::Resolved {
            cards: kanban_domain::resolved::Collection {
                by_id: [(card_id, LoadState::Loaded(card))].into(),
                ..Default::default()
            },
            ..Default::default()
        });
        NoProjections.resync(&app.model, changed);
    }

    #[test]
    fn test_card_list_action_move_column_with_a_not_loaded_cards_tier_declines() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");
        let card_before = app.ctx.get_card(card_id).unwrap().unwrap();

        invalidate_cards_tier(&mut app);

        app.handle_sprint_detail_key(KeyCode::Char('L'));

        assert_error_banner(&app, "Cards are not loaded yet");
        let card_after = app.ctx.get_card(card_id).unwrap().unwrap();
        assert_eq!(
            card_after.column_id, card_before.column_id,
            "card's column must be unchanged when the handler declines"
        );
    }

    #[test]
    fn test_handle_manage_parents_with_a_not_loaded_cards_tier_declines() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let card_id = ids[1];
        app.selection.active_card_id = Some(card_id);

        invalidate_cards_tier(&mut app);
        pin_card_by_id(&mut app, card_id);

        app.handle_manage_parents();

        assert_error_banner(&app, "Cards are not loaded yet");
        assert_ne!(
            app.mode,
            AppMode::Dialog(DialogMode::ManageParents),
            "the ManageParents dialog must not open while the cards tier is not loaded"
        );
    }

    #[test]
    fn test_handle_manage_children_with_a_not_loaded_cards_tier_declines() {
        let mut app = App::test_default();
        let ids = seed_chain(&mut app, &["Parent", "Child"]);
        let card_id = ids[0];
        app.selection.active_card_id = Some(card_id);

        invalidate_cards_tier(&mut app);
        pin_card_by_id(&mut app, card_id);

        app.handle_manage_children();

        assert_error_banner(&app, "Cards are not loaded yet");
        assert_ne!(
            app.mode,
            AppMode::Dialog(DialogMode::ManageChildren),
            "the ManageChildren dialog must not open while the cards tier is not loaded"
        );
    }

    #[test]
    fn test_toggle_completion_for_card_ids_with_a_not_loaded_cards_tier_declines() {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");

        invalidate_cards_tier(&mut app);

        app.toggle_completion_for_card_ids(vec![card_id]);

        assert_error_banner(&app, "Cards are not loaded yet");
        let card = app.ctx.get_card(card_id).unwrap().unwrap();
        assert_eq!(
            card.status,
            CardStatus::Todo,
            "status must be unchanged when the handler declines"
        );
    }

    #[test]
    fn test_toggle_completion_for_card_ids_with_a_failed_per_id_entry_for_an_unresolvable_id_declines(
    ) {
        let mut app = App::test_default();
        let card_id = seed_sprint_with_card(&mut app, "task");
        let unresolvable_id = uuid::Uuid::new_v4();

        let changed = app.model.apply_resolved(kanban_domain::Resolved {
            cards: kanban_domain::resolved::Collection {
                by_id: [(
                    unresolvable_id,
                    kanban_domain::LoadState::Failed(std::sync::Arc::new(
                        kanban_domain::KanbanError::unsupported("boom"),
                    )),
                )]
                .into(),
                ..Default::default()
            },
            ..Default::default()
        });
        app.controller.resync(&app.model, changed);

        app.toggle_completion_for_card_ids(vec![card_id, unresolvable_id]);

        assert_error_banner(&app, "Cards are not loaded yet");
        let card = app.ctx.get_card(card_id).unwrap().unwrap();
        assert_eq!(
            card.status,
            CardStatus::Todo,
            "a Failed resolution for one selected id must decline the whole batch, not silently toggle the resolvable one"
        );
    }

    fn seed_board_with_scoped_sprints(
        app: &mut App,
        build_scoped: impl FnOnce(uuid::Uuid) -> Vec<kanban_domain::Sprint>,
    ) -> uuid::Uuid {
        use kanban_domain::resolved::Collection;
        use kanban_domain::{Column, DependencyGraph, Resolved};

        let board = kanban_domain::Board::new("Board", None::<String>);
        let board_id = board.id;
        let column = Column::new(board_id, "Todo", 0);
        let scoped = build_scoped(board_id);

        let resolved = Resolved {
            boards: Collection {
                all: LoadState::Loaded(vec![board]),
                ..Default::default()
            },
            columns: Collection {
                by_parent: [(board_id, LoadState::Loaded(vec![column]))].into(),
                ..Default::default()
            },
            sprints: Collection {
                by_parent: [(board_id, LoadState::Loaded(scoped))].into(),
                ..Default::default()
            },
            graph: LoadState::Loaded(DependencyGraph::default()),
            ..Default::default()
        };
        let changed = app.model.apply_resolved(resolved);
        app.controller.resync(&app.model, changed);
        app.selection.active_board_id = Some(board_id);
        app.prepare_frame();
        board_id
    }

    #[test]
    fn test_board_detail_sprint_nav_uses_scoped_tier_rows() {
        let mut app = App::test_default();
        let board_id = seed_board_with_scoped_sprints(&mut app, |board_id| {
            vec![
                kanban_domain::Sprint::new(board_id, 1, None, None::<String>),
                kanban_domain::Sprint::new(board_id, 2, None, None::<String>),
            ]
        });

        app.selection.active_board_id = Some(board_id);
        app.focus.board_focus = BoardFocus::Sprints;
        app.selection.sprint.set(Some(0));

        app.handle_board_detail_navigation_key(KeyCode::Char('j'));

        assert_eq!(app.selection.sprint.get(), Some(1));
        assert_eq!(app.focus.board_focus, BoardFocus::Sprints);
        assert_no_banner(&app);
    }

    #[test]
    fn test_board_detail_sprint_enter_opens_the_sprint_the_scoped_tier_shows() {
        let mut app = App::test_default();
        let s2_id = std::cell::Cell::new(uuid::Uuid::nil());
        let board_id = seed_board_with_scoped_sprints(&mut app, |board_id| {
            let s1 = kanban_domain::Sprint::new(board_id, 1, None, None::<String>);
            let s2 = kanban_domain::Sprint::new(board_id, 2, None, None::<String>);
            s2_id.set(s2.id);
            vec![s1, s2]
        });
        let s2_id = s2_id.get();

        app.selection.active_board_id = Some(board_id);
        app.focus.board_focus = BoardFocus::Sprints;
        app.selection.sprint.set(Some(1));

        app.handle_board_detail_navigation_key(KeyCode::Enter);

        assert_eq!(app.selection.active_sprint_id, Some(s2_id));
        assert_eq!(app.mode, AppMode::SprintDetail);
        assert_no_banner(&app);
    }

    #[test]
    fn test_column_focus_exit_upwards_lands_on_the_last_scoped_sprint_row() {
        let mut app = App::test_default();
        let board_id = seed_board_with_scoped_sprints(&mut app, |board_id| {
            vec![
                kanban_domain::Sprint::new(board_id, 1, None, None::<String>),
                kanban_domain::Sprint::new(board_id, 2, None, None::<String>),
            ]
        });

        app.selection.active_board_id = Some(board_id);
        app.focus.board_focus = BoardFocus::Columns;
        app.dialog_input.column_list.update_item_count(1);
        app.dialog_input.column_list.set_selected_index(Some(0));

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(app.focus.board_focus, BoardFocus::Sprints);
        assert_eq!(app.selection.sprint.get(), Some(1));
    }

    #[test]
    fn test_column_focus_from_name_section_up_lands_on_last_column() {
        let mut app = App::test_default();
        seed_board_with_columns(&mut app, 3);

        app.focus.board_focus = BoardFocus::Name;

        app.handle_board_detail_navigation_key(KeyCode::Char('k'));

        assert_eq!(
            app.focus.board_focus,
            BoardFocus::Columns,
            "up from the Name section must wrap into the Columns section"
        );
        assert_eq!(
            app.dialog_input.column_list.get_selected_index(),
            Some(2),
            "the wrap enters Columns from above, so it must land on the last column"
        );
        assert_no_banner(&app);
    }
}

#[cfg(test)]
mod visible_board_columns_tests {
    use crate::App;
    use kanban_domain::resolved::Collection;
    use kanban_domain::{Board, Column, DependencyGraph, LoadState, Resolved};
    use std::collections::HashMap;

    fn base_resolved(board: &Board) -> Resolved {
        Resolved {
            boards: Collection {
                all: LoadState::Loaded(vec![board.clone()]),
                ..Default::default()
            },
            graph: LoadState::Loaded(DependencyGraph::default()),
            ..Default::default()
        }
    }

    #[test]
    fn test_visible_board_columns_reads_only_the_scoped_tier() {
        let board = Board::new("B", None::<String>);
        let col_a = Column::new(board.id, "A", 1);
        let col_b = Column::new(board.id, "B", 0);

        let mut app = App::test_default();
        let mut resolved = base_resolved(&board);
        resolved.columns = Collection {
            by_parent: HashMap::from([(
                board.id,
                LoadState::Loaded(vec![col_a.clone(), col_b.clone()]),
            )]),
            ..Default::default()
        };
        let _ = app.model.apply_resolved(resolved);
        match app.visible_board_columns(board.id) {
            LoadState::Loaded(columns) => {
                assert_eq!(
                    columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
                    vec!["B", "A"],
                    "position order wins, sourced from the scoped tier"
                );
            }
            other => panic!("expected the scoped tier, got {other:?}"),
        }

        let app = App::test_default();
        assert!(app.visible_board_columns(board.id).is_not_loaded());

        let mut app = App::test_default();
        let mut resolved = base_resolved(&board);
        resolved.columns = Collection {
            by_parent: HashMap::from([(
                board.id,
                LoadState::Failed(std::sync::Arc::new(
                    kanban_domain::KanbanError::unsupported("boom"),
                )),
            )]),
            ..Default::default()
        };
        let _ = app.model.apply_resolved(resolved);
        assert!(app.visible_board_columns(board.id).is_failed());
    }
}

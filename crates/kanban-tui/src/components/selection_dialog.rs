use crate::app::App;
use crate::theme::ThemeToken;
use crate::ui::{load_state_body, render_unavailable_panel};
use kanban_domain::{LoadState, SprintStatus};
use kanban_view::selection_dialog::{
    popup_index_of_board_sort_field, popup_index_of_sort_field, BOARD_SORT_FIELD_POPUP_ORDER,
    SORT_FIELD_POPUP_ORDER,
};
use kanban_view::sprint_assign_list::build_entries;
use ratatui::Frame;

pub trait SelectionDialog {
    fn title(&self) -> &str;
    fn get_current_selection(&self, app: &App) -> usize;
    fn options_count(&self, app: &App) -> usize;
    fn render(&self, app: &App, frame: &mut Frame);
}

pub struct PriorityDialog;

impl SelectionDialog for PriorityDialog {
    fn title(&self) -> &str {
        "Set Priority"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.get_current_priority_selection_index()
    }

    fn options_count(&self, _app: &App) -> usize {
        4 // Low, Medium, High, Critical
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::render_selection_popup_with_list_items;
        use crate::theme::*;
        use kanban_domain::CardPriority;
        use ratatui::widgets::ListItem;

        let priorities = [
            CardPriority::Low,
            CardPriority::Medium,
            CardPriority::High,
            CardPriority::Critical,
        ];

        let selected = app.dialog_input.priority_selection.get();

        let items: Vec<ListItem> = priorities
            .iter()
            .enumerate()
            .map(|(idx, priority)| {
                let style = if Some(idx) == selected {
                    bold_highlight()
                } else {
                    app.text_styles().normal
                };
                ListItem::new(format!("{:?}", priority)).style(style)
            })
            .collect();

        render_selection_popup_with_list_items(
            frame,
            "Set Priority",
            items,
            30,
            40,
            app.accent_styles(),
        );
    }
}

pub struct BulkPriorityDialog {
    pub count: usize,
}

impl SelectionDialog for BulkPriorityDialog {
    fn title(&self) -> &str {
        "Set Priority (Bulk)"
    }

    fn get_current_selection(&self, _app: &App) -> usize {
        0
    }

    fn options_count(&self, _app: &App) -> usize {
        4 // Low, Medium, High, Critical
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::render_selection_popup_with_list_items;
        use crate::theme::*;
        use kanban_domain::CardPriority;
        use ratatui::widgets::ListItem;

        let priorities = [
            CardPriority::Low,
            CardPriority::Medium,
            CardPriority::High,
            CardPriority::Critical,
        ];

        let selected = app.dialog_input.priority_selection.get();

        let items: Vec<ListItem> = priorities
            .iter()
            .enumerate()
            .map(|(idx, priority)| {
                let style = if Some(idx) == selected {
                    bold_highlight()
                } else {
                    app.text_styles().normal
                };
                ListItem::new(format!("{:?}", priority)).style(style)
            })
            .collect();

        let title = format!("Set Priority ({} cards)", self.count);
        render_selection_popup_with_list_items(frame, &title, items, 35, 40, app.accent_styles());
    }
}

pub struct SortFieldDialog;

impl SelectionDialog for SortFieldDialog {
    fn title(&self) -> &str {
        "Order Tasks By"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.get_current_sort_field_selection_index()
    }

    fn options_count(&self, _app: &App) -> usize {
        SORT_FIELD_POPUP_ORDER.len()
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::render_selection_popup_with_lines;
        use kanban_domain::SortOrder;

        let active_idx = app.filter.current_sort_field.map(popup_index_of_sort_field);

        render_selection_popup_with_lines(
            frame,
            "Order Tasks By",
            Some("Select sort field:"),
            SORT_FIELD_POPUP_ORDER.iter(),
            |_idx, entry, _is_selected, is_active| {
                let (_field, label) = **entry;
                let order_indicator = if is_active {
                    match app.filter.current_sort_order {
                        Some(SortOrder::Ascending) => Some(" (↑)".to_string()),
                        Some(SortOrder::Descending) => Some(" (↓)".to_string()),
                        None => None,
                    }
                } else {
                    None
                };

                (label.to_string(), order_indicator)
            },
            app.filter.sort_field_selection.get(),
            active_idx,
            60,
            50,
            app.highlight_bg(),
            app.text_styles(),
            app.accent_styles(),
        );
    }
}

/// Field picker for the PROJECTS panel sort — the board-side analogue of
/// [`SortFieldDialog`]. Same list-with-active-order-indicator layout, but
/// backed by [`BOARD_SORT_FIELD_POPUP_ORDER`] and whichever partition (live or
/// archived) is currently active on the model.
pub struct BoardSortFieldDialog;

impl SelectionDialog for BoardSortFieldDialog {
    fn title(&self) -> &str {
        "Order Projects By"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.get_current_board_sort_field_selection_index()
    }

    fn options_count(&self, _app: &App) -> usize {
        BOARD_SORT_FIELD_POPUP_ORDER.len()
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::render_selection_popup_with_lines;
        use kanban_domain::SortOrder;

        let want_archived = matches!(app.get_base_mode(), crate::app::AppMode::ArchivedBoardsView);
        let (active_field, active_order) = app.controller.board_sort(want_archived);
        let active_idx = Some(popup_index_of_board_sort_field(active_field));

        render_selection_popup_with_lines(
            frame,
            "Order Projects By",
            Some("Select sort field:"),
            BOARD_SORT_FIELD_POPUP_ORDER.iter(),
            |_idx, entry, _is_selected, is_active| {
                let (_field, label) = **entry;
                let order_indicator = if is_active {
                    match active_order {
                        SortOrder::Ascending => Some(" (↑)".to_string()),
                        SortOrder::Descending => Some(" (↓)".to_string()),
                    }
                } else {
                    None
                };

                (label.to_string(), order_indicator)
            },
            app.filter.board_sort_field_selection.get(),
            active_idx,
            60,
            50,
            app.highlight_bg(),
            app.text_styles(),
            app.accent_styles(),
        );
    }
}

pub struct CarryOverSprintDialog {
    pub card_count: usize,
}

impl SelectionDialog for CarryOverSprintDialog {
    fn title(&self) -> &str {
        "Carry Over to Sprint"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.dialog_input
            .carry_over_sprint_selection
            .get()
            .unwrap_or(0)
    }

    fn options_count(&self, app: &App) -> usize {
        let Some(board) = app.active_board() else {
            return 0;
        };
        match app.model.board_sprints_state(board.id) {
            LoadState::Loaded(sprints) => sprints
                .iter()
                .filter(|s| s.status == SprintStatus::Planning)
                .count(),
            _ => 0,
        }
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::centered_rect;
        use ratatui::{
            layout::{Constraint, Direction, Layout},
            style::Style,
            text::{Line, Span},
            widgets::{Block, Borders, Clear, Paragraph},
        };

        let theme = app.theme();
        let highlight_bg = app.highlight_bg();
        let area = centered_rect(60, 50, frame.area());
        frame.render_widget(Clear, area);

        let title = format!("Carry Over to Sprint ({} cards)", self.card_count);
        let block = Block::default()
            .title(title.as_str())
            .borders(Borders::ALL)
            .style(Style::default().bg(theme.color(ThemeToken::PopupBg)));

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([Constraint::Length(1), Constraint::Min(0)])
            .split(inner);

        let label =
            Paragraph::new("Select target sprint:").style(theme.style(ThemeToken::HighlightText));
        frame.render_widget(label, chunks[0]);

        let mut lines = vec![];

        if let Some(board) = app.active_board() {
            match app.model.board_sprints_state(board.id) {
                LoadState::Loaded(sprints) => {
                    let planning_sprints: Vec<_> = sprints
                        .iter()
                        .filter(|s| s.status == SprintStatus::Planning)
                        .collect();

                    for (idx, sprint) in planning_sprints.iter().enumerate() {
                        let is_selected =
                            app.dialog_input.carry_over_sprint_selection.get() == Some(idx);

                        let style = if is_selected {
                            theme.style(ThemeToken::NormalText).bg(highlight_bg)
                        } else {
                            theme.style(ThemeToken::NormalText)
                        };

                        let prefix = if is_selected { "> " } else { "  " };
                        let sprint_name = sprint.formatted_name(board, None);

                        lines.push(Line::from(Span::styled(
                            format!("{}{}", prefix, sprint_name),
                            style,
                        )));
                    }
                }
                other => lines.extend(load_state_body("Sprints", &other, app.text_styles())),
            }
        }

        let list = Paragraph::new(lines);
        frame.render_widget(list, chunks[1]);
    }
}

pub struct SprintAssignDialog;

impl SelectionDialog for SprintAssignDialog {
    fn title(&self) -> &str {
        "Assign to Sprint"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.get_current_sprint_selection_index()
    }

    fn options_count(&self, app: &App) -> usize {
        let Some(board) = app.active_board() else {
            return 1;
        };
        match app.model.board_sprints_state(board.id) {
            LoadState::Loaded(sprints) => {
                build_entries(sprints, board.id, chrono::Utc::now()).len()
            }
            _ => 1,
        }
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::centered_rect;
        use ratatui::{
            layout::{Constraint, Direction, Layout},
            style::Style,
            text::{Line, Span},
            widgets::{Block, Borders, Clear, Paragraph},
        };

        let theme = app.theme();
        let area = centered_rect(60, 50, frame.area());
        frame.render_widget(Clear, area);

        let block = Block::default()
            .title("Assign to Sprint")
            .borders(Borders::ALL)
            .style(Style::default().bg(theme.color(ThemeToken::PopupBg)));

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(inner);

        frame.render_widget(
            Paragraph::new("Select sprint:").style(theme.style(ThemeToken::HighlightText)),
            chunks[0],
        );
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Space: select | Enter: assign | Esc: cancel",
                theme.style(ThemeToken::SecondaryText),
            ))),
            chunks[2],
        );

        let Some(board) = app.active_board() else {
            return;
        };
        match app.model.board_sprints_state(board.id) {
            LoadState::Loaded(sprints) => {
                app.dialog_input.assign_sprint_picker.render(
                    frame,
                    chunks[1],
                    sprints,
                    board,
                    chrono::Utc::now(),
                    app.highlight_bg(),
                );
            }
            other => {
                render_unavailable_panel(frame, chunks[1], "Sprint", &other, app.text_styles())
            }
        }
    }
}

pub struct ColumnDefaultStatusDialog;

impl SelectionDialog for ColumnDefaultStatusDialog {
    fn title(&self) -> &str {
        "Set Default Status"
    }

    fn get_current_selection(&self, app: &App) -> usize {
        app.dialog_input.default_status_selection.get().unwrap_or(0)
    }

    fn options_count(&self, _app: &App) -> usize {
        kanban_view::selection_dialog::DEFAULT_STATUS_POPUP_ORDER.len()
    }

    fn render(&self, app: &App, frame: &mut Frame) {
        use crate::components::render_selection_popup_with_list_items;
        use crate::theme::*;
        use ratatui::widgets::ListItem;

        let selected = app.dialog_input.default_status_selection.get();

        let items: Vec<ListItem> = kanban_view::selection_dialog::DEFAULT_STATUS_POPUP_ORDER
            .iter()
            .enumerate()
            .map(|(idx, (_, label))| {
                let style = if Some(idx) == selected {
                    bold_highlight()
                } else {
                    app.text_styles().normal
                };
                ListItem::new(*label).style(style)
            })
            .collect();

        render_selection_popup_with_list_items(
            frame,
            "Set Default Status",
            items,
            30,
            40,
            app.accent_styles(),
        );
    }
}

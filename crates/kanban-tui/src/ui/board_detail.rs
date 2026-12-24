use crate::app::{App, BoardFocus};
use crate::components::*;
use crate::theme::*;
use crate::ui::load_state_body;
use kanban_core::viewport::scroll_offset_to_keep_visible;
use kanban_domain::card_lifecycle::sorted_board_columns;
use kanban_domain::{LoadState, SprintStatus};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub(super) fn render_board_detail_view(app: &mut App, frame: &mut Frame, area: Rect) {
    // Resolve the board by identity so board detail works for a live OR archived
    // board without branching — a board is a board. Cloned so the borrow of
    // `app` doesn't outlive the `&mut App` the columns list needs below.
    if let Some(board) = app.board_in_context().cloned() {
        {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(5),
                    Constraint::Length(8),
                    Constraint::Percentage(30),
                    Constraint::Percentage(35),
                    Constraint::Percentage(35),
                ])
                .split(area);

            render_board_name_field(app, &board, frame, chunks[0]);
            render_board_description_field(app, &board, frame, chunks[1]);
            render_board_settings_section(app, &board, frame, chunks[2]);
            render_board_sprints_list(app, &board, frame, chunks[3]);
            render_board_columns_list(app, &board, frame, chunks[4]);
        }
    }
}

fn render_board_name_field(app: &App, board: &kanban_domain::Board, frame: &mut Frame, area: Rect) {
    let name_config = FieldSectionConfig::new("Project Name")
        .with_focus_indicator("Project Name [1]")
        .focused(app.focus.board_focus == BoardFocus::Name)
        .with_accent(app.accent_styles());
    let name = Paragraph::new(board.name.clone())
        .style(bold_highlight())
        .block(name_config.block());
    frame.render_widget(name, area);
}

fn render_board_description_field(
    app: &App,
    board: &kanban_domain::Board,
    frame: &mut Frame,
    area: Rect,
) {
    let desc_config = FieldSectionConfig::new("Description")
        .with_focus_indicator("Description [2]")
        .focused(app.focus.board_focus == BoardFocus::Description)
        .with_accent(app.accent_styles());
    let desc_lines = if let Some(desc_text) = &board.description {
        crate::markdown_renderer::render_markdown(desc_text)
    } else {
        vec![Line::from(Span::styled(
            "No description",
            app.text_styles().secondary,
        ))]
    };
    let desc = Paragraph::new(desc_lines).block(desc_config.block());
    frame.render_widget(desc, area);
}

fn render_board_settings_section(
    app: &App,
    board: &kanban_domain::Board,
    frame: &mut Frame,
    area: Rect,
) {
    let settings_config = FieldSectionConfig::new("Settings")
        .with_focus_indicator("Settings [3]")
        .focused(app.focus.board_focus == BoardFocus::Settings)
        .with_accent(app.accent_styles());

    let text_styles = app.text_styles();
    let mut settings_lines = vec![
        if let Some(prefix) = &board.sprint_prefix {
            metadata_line_styled("Sprint Prefix", prefix, active_item(), text_styles)
        } else {
            Line::from(vec![
                Span::styled("Sprint Prefix: ", app.text_styles().secondary),
                Span::styled(
                    app.app_config.effective_default_sprint_prefix().to_string(),
                    app.text_styles().normal,
                ),
                Span::styled(" (default)", app.text_styles().secondary),
            ])
        },
        if let Some(prefix) = &board.card_prefix {
            metadata_line_styled("Card Prefix", prefix, active_item(), text_styles)
        } else {
            Line::from(vec![
                Span::styled("Card Prefix: ", app.text_styles().secondary),
                Span::styled(
                    app.app_config.effective_default_card_prefix().to_string(),
                    app.text_styles().normal,
                ),
                Span::styled(" (default)", app.text_styles().secondary),
            ])
        },
    ];

    if let LoadState::Loaded(sprints) = app.model.board_sprints_state(board.id) {
        if let Some(sprint_prefix) =
            kanban_domain::get_active_sprint_card_prefix_override(board, sprints)
        {
            settings_lines.push(metadata_line_styled(
                "Active Sprint Card Prefix",
                sprint_prefix,
                Style::default().fg(Color::Cyan),
                text_styles,
            ));
        }
    }

    settings_lines.push(Line::from(""));
    settings_lines.push(metadata_line(
        "Sprint Duration",
        board
            .sprint_duration_days
            .map(|d| format!("{} days", d))
            .unwrap_or_else(|| "(not set)".to_string()),
        text_styles,
    ));

    let available_names: Vec<&str> = board
        .sprint_names
        .iter()
        .skip(board.sprint_name_used_count)
        .map(|s| s.as_str())
        .collect();

    if !available_names.is_empty() {
        settings_lines.push(metadata_line(
            "Sprint Names",
            available_names.join(", "),
            text_styles,
        ));
    }

    let settings = Paragraph::new(settings_lines).block(settings_config.block());
    frame.render_widget(settings, area);
}

fn render_board_sprints_list(
    app: &App,
    board: &kanban_domain::Board,
    frame: &mut Frame,
    area: Rect,
) {
    let highlight_bg = app.highlight_bg();

    let sprints_config = FieldSectionConfig::new("Sprints")
        .with_focus_indicator("Sprints [4]")
        .focused(app.focus.board_focus == BoardFocus::Sprints)
        .with_accent(app.accent_styles());

    let mut sprint_lines = vec![];

    let board_sprints_view = app.board_sprints_view(board.id);
    match &board_sprints_view {
        LoadState::Loaded(board_sprints) => {
            if board_sprints.is_empty() {
                sprint_lines.push(Line::from(Span::styled(
                    "  No sprints yet. Press 'n' to create one!",
                    app.text_styles().secondary,
                )));
            } else {
                let all_cards = app.controller.live_cards().loaded().copied().unwrap_or(&[]);
                for (sprint_idx, sprint) in board_sprints.iter().enumerate() {
                    let is_selected = app.selection.sprint.get() == Some(sprint_idx);
                    let is_focused = app.focus.board_focus == BoardFocus::Sprints;

                    let status_symbol = match sprint.status {
                        SprintStatus::Planning => "○",
                        SprintStatus::Active => "●",
                        SprintStatus::Completed => "✓",
                        SprintStatus::Cancelled => "✗",
                    };

                    let sprint_name = sprint.formatted_name(board, None);

                    let card_count = all_cards
                        .iter()
                        .filter(|c| c.sprint_id == Some(sprint.id))
                        .count();

                    let is_active_sprint = board.active_sprint_id == Some(sprint.id);
                    let is_ended = sprint.is_ended(chrono::Utc::now());

                    let mut base_style = app.text_styles().normal;
                    if is_selected && is_focused {
                        base_style = base_style.bg(highlight_bg);
                    }

                    let mut spans = vec![
                        Span::styled(
                            format!("{} ", status_symbol),
                            sprint_status_style(sprint.status),
                        ),
                        Span::styled(sprint_name, base_style),
                        Span::styled(format!(" ({})", card_count), app.text_styles().secondary),
                    ];

                    if is_active_sprint {
                        let mut active_style = active_item();
                        if is_selected && is_focused {
                            active_style = active_style.bg(highlight_bg);
                        }
                        spans.push(Span::styled(" Active", active_style));
                    }

                    if is_ended {
                        let mut ended_style = ended_marker();
                        if is_selected && is_focused {
                            ended_style = ended_style.bg(highlight_bg);
                        }
                        spans.push(Span::styled(" Ended", ended_style));
                    }

                    sprint_lines.push(Line::from(spans));
                }
            }
        }
        _ => sprint_lines.extend(load_state_body(
            "Sprints",
            &board_sprints_view.as_ref().map(Vec::as_slice),
            app.text_styles(),
        )),
    }

    let selected_idx = app.selection.sprint.get().unwrap_or(0);
    let viewport_height = area.height.saturating_sub(2) as usize;
    let scroll = scroll_offset_to_keep_visible(
        app.selection.sprint_scroll.get(),
        selected_idx,
        viewport_height,
    );
    app.selection.sprint_scroll.set(scroll);
    let sprints = Paragraph::new(sprint_lines)
        .block(sprints_config.block())
        .scroll((scroll as u16, 0));
    frame.render_widget(sprints, area);
}

fn render_board_columns_list(
    app: &mut App,
    board: &kanban_domain::Board,
    frame: &mut Frame,
    area: Rect,
) {
    let highlight_bg = app.highlight_bg();
    let text_styles = app.text_styles();

    let columns_config = FieldSectionConfig::new("Columns")
        .with_focus_indicator("Columns [5]")
        .focused(app.focus.board_focus == BoardFocus::Columns)
        .with_accent(app.accent_styles());

    let mut column_lines = vec![];

    match app.model.board_columns_state(board.id) {
        LoadState::Loaded(columns) => {
            let total_columns = sorted_board_columns(board.id, columns).len();
            let board_columns = app
                .visible_board_columns(board.id)
                .loaded_or_empty()
                .to_vec();

            if board_columns.is_empty() {
                column_lines.push(Line::from(Span::styled(
                    columns_empty_state_message(total_columns),
                    app.text_styles().secondary,
                )));
            } else {
                let all_cards = app.controller.live_cards().loaded().copied().unwrap_or(&[]);
                let is_focused = app.focus.board_focus == BoardFocus::Columns;
                let viewport_height = area.height.saturating_sub(2) as usize;
                let primary_completion_id =
                    kanban_domain::completion_derivation::primary_completion_column(
                        board.id, columns,
                    )
                    .map(|c| c.id);

                // Refreshed here rather than relying on a handler having run first:
                // jumping straight to the Columns panel (key '5') sets focus without
                // touching the list.
                app.dialog_input
                    .column_list
                    .update_item_count(board_columns.len());
                app.dialog_input
                    .column_list
                    .ensure_selected_visible(viewport_height);
                let render_info = app
                    .dialog_input
                    .column_list
                    .get_render_info(viewport_height);
                let selected_idx = app.dialog_input.column_list.get_selected_index();

                for &column_idx in &render_info.visible_indices {
                    let Some(column) = board_columns.get(column_idx) else {
                        continue;
                    };
                    let is_selected = selected_idx == Some(column_idx);

                    let card_count = all_cards
                        .iter()
                        .filter(|c| c.column_id == column.id)
                        .count();

                    let mut base_style = app.text_styles().normal;
                    if is_selected && is_focused {
                        base_style = base_style.bg(highlight_bg);
                    }

                    let mut spans = vec![
                        Span::styled(
                            format!("{}. ", column.position + 1),
                            app.text_styles().secondary,
                        ),
                        Span::styled(column.name.clone(), base_style),
                        Span::styled(format!(" ({})", card_count), app.text_styles().secondary),
                    ];
                    if let Some(suffix) = column_status_suffix(column, primary_completion_id) {
                        spans.push(Span::styled(
                            format!(" {}", suffix),
                            app.text_styles().secondary,
                        ));
                    }

                    column_lines.push(Line::from(spans));
                }
            }
        }
        other => column_lines.extend(load_state_body("Columns", &other, text_styles)),
    }

    let columns_widget = Paragraph::new(column_lines).block(columns_config.block());
    frame.render_widget(columns_widget, area);
}

fn column_status_suffix(
    column: &kanban_domain::Column,
    primary_completion_id: Option<uuid::Uuid>,
) -> Option<String> {
    let status = column.default_status?;
    let label = kanban_view::selection_dialog::default_status_label(Some(status));
    let star = if primary_completion_id == Some(column.id) {
        "*"
    } else {
        ""
    };
    Some(format!("[{}{}]", label, star))
}

fn columns_empty_state_message(total_columns: usize) -> &'static str {
    if total_columns == 0 {
        "  No columns yet. Press 'n' to create one!"
    } else {
        "  No columns match search"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanban_domain::{CardStatus, Column};
    use uuid::Uuid;

    fn make_column(default_status: Option<CardStatus>) -> Column {
        let mut col = Column::new(Uuid::new_v4(), "col", 0);
        col.default_status = default_status;
        col
    }

    #[test]
    fn test_column_status_suffix_for_primary_completion_column_is_done_starred() {
        let col = make_column(Some(CardStatus::Done));
        assert_eq!(
            column_status_suffix(&col, Some(col.id)),
            Some("[Done*]".to_string())
        );
    }

    #[test]
    fn test_column_status_suffix_for_secondary_done_column_is_done() {
        let col = make_column(Some(CardStatus::Done));
        assert_eq!(
            column_status_suffix(&col, Some(Uuid::new_v4())),
            Some("[Done]".to_string())
        );
    }

    #[test]
    fn test_column_status_suffix_for_in_progress_column_is_unstarred_label() {
        let col = make_column(Some(CardStatus::InProgress));
        assert_eq!(
            column_status_suffix(&col, Some(Uuid::new_v4())),
            Some("[In Progress]".to_string())
        );
    }

    #[test]
    fn test_column_status_suffix_without_default_status_is_none() {
        let col = make_column(None);
        assert_eq!(column_status_suffix(&col, Some(Uuid::new_v4())), None);
    }

    #[test]
    fn test_columns_empty_state_message_when_board_has_no_columns() {
        assert_eq!(
            columns_empty_state_message(0),
            "  No columns yet. Press 'n' to create one!"
        );
    }

    #[test]
    fn test_columns_empty_state_message_when_search_matches_nothing() {
        assert_eq!(columns_empty_state_message(3), "  No columns match search");
    }
}

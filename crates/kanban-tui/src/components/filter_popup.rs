use crate::app::App;
use crate::components::centered_rect;
use crate::theme::*;
use crate::ui::load_state_body;
use kanban_core::viewport::scroll_offset_to_keep_visible;
use kanban_domain::LoadState;
use kanban_view::filters::FilterDialogState;
use kanban_view::sprint_assign_list::ordered_for_filter_dialog;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_filter_options_popup(app: &App, frame: &mut Frame) {
    let area = centered_rect(70, 75, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title("Filter Options")
        .borders(Borders::ALL)
        .border_style(app.accent_styles().focused);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Min(8),
        ])
        .split(inner);

    if let Some(ref dialog_state) = app.filter.dialog_state {
        render_filter_sprints_section(app, frame, chunks[0], dialog_state);
        let text_styles = app.text_styles();
        let accent = app.accent_styles();
        render_filter_date_range_section(
            frame,
            chunks[1],
            dialog_state.section_index,
            text_styles,
            accent,
        );
        render_filter_labels_section(frame, chunks[2], dialog_state, text_styles, accent);
    }
}

fn render_filter_sprints_section(
    app: &App,
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    dialog_state: &FilterDialogState,
) {
    let section_index = dialog_state.section_index;

    let mut sprint_lines = vec![Line::from(Span::styled(
        "Sprints",
        if section_index == 0 {
            bold_highlight()
        } else {
            app.text_styles().normal
        },
    ))];

    let unassigned_cursor = if section_index == 0 && dialog_state.item_selection == 0 {
        "> "
    } else {
        "  "
    };

    sprint_lines.push(Line::from(vec![
        Span::raw(unassigned_cursor),
        Span::styled(
            if dialog_state.filters.show_unassigned_sprints {
                "[✓]"
            } else {
                "[ ]"
            },
            app.text_styles().normal,
        ),
        Span::raw(" "),
        Span::styled(
            "Show cards with unassigned sprints",
            app.text_styles().normal,
        ),
    ]));

    sprint_lines.push(Line::from(Span::styled(
        "─────────────────────────",
        app.text_styles().secondary,
    )));

    if let Some(board) = app.active_board() {
        let board_sprints_view = app.board_sprints_view(board.id);
        match &board_sprints_view {
            LoadState::Loaded(board_sprints) => {
                let ordered =
                    ordered_for_filter_dialog(board_sprints, board.id, chrono::Utc::now());
                if ordered.is_empty() {
                    sprint_lines.push(Line::from(Span::styled(
                        "  (no sprints available)",
                        app.text_styles().secondary,
                    )));
                } else {
                    for (idx, sprint) in ordered.iter().enumerate() {
                        let is_selected = dialog_state
                            .filters
                            .selected_sprint_ids
                            .contains(&sprint.id);
                        let cursor = if section_index == 0 && dialog_state.item_selection == idx + 1
                        {
                            "> "
                        } else {
                            "  "
                        };

                        sprint_lines.push(Line::from(vec![
                            Span::raw(cursor),
                            Span::styled(
                                if is_selected { "[✓]" } else { "[ ]" },
                                app.text_styles().normal,
                            ),
                            Span::raw(" "),
                            Span::styled(
                                sprint.formatted_name(board, None),
                                app.text_styles().normal,
                            ),
                        ]));
                    }
                }
            }
            _ => sprint_lines.extend(load_state_body(
                "Sprints",
                &board_sprints_view.as_ref().map(Vec::as_slice),
                app.text_styles(),
            )),
        }
    }

    let selected_line_idx = if dialog_state.item_selection == 0 {
        1
    } else {
        dialog_state.item_selection + 2
    };
    let viewport_height = area.height.saturating_sub(2) as usize;
    let scroll = scroll_offset_to_keep_visible(
        dialog_state.item_scroll.get(),
        selected_line_idx,
        viewport_height,
    );
    dialog_state.item_scroll.set(scroll);
    let section = Paragraph::new(sprint_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(if section_index == 0 {
                    app.accent_styles().focused
                } else {
                    Style::default()
                }),
        )
        .scroll((scroll as u16, 0));
    frame.render_widget(section, area);
}

fn render_filter_date_range_section(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    section_index: usize,
    text_styles: crate::theme::TextStyles,
    accent: crate::theme::AccentStyles,
) {
    let date_lines = vec![
        Line::from(Span::styled(
            "Date Range (Future)",
            if section_index == 1 {
                bold_highlight()
            } else {
                text_styles.secondary
            },
        )),
        Line::from(Span::styled(
            "  Filter by last updated or created date",
            text_styles.secondary,
        )),
    ];

    let section =
        Paragraph::new(date_lines).block(Block::default().borders(Borders::ALL).border_style(
            if section_index == 1 {
                accent.focused
            } else {
                Style::default()
            },
        ));
    frame.render_widget(section, area);
}

fn render_filter_labels_section(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    dialog_state: &FilterDialogState,
    text_styles: crate::theme::TextStyles,
    accent: crate::theme::AccentStyles,
) {
    let section_index = dialog_state.section_index;

    let mut lines = vec![Line::from(Span::styled(
        "Labels",
        if section_index == 2 {
            bold_highlight()
        } else {
            text_styles.normal
        },
    ))];

    if dialog_state.all_labels.is_empty() {
        lines.push(Line::from(Span::styled(
            "  (no labels in registry)",
            text_styles.secondary,
        )));
    } else {
        for (idx, label) in dialog_state.all_labels.iter().enumerate() {
            let selected = dialog_state.filters.selected_labels.contains(&label.name);
            let cursor = if section_index == 2 && idx == dialog_state.item_selection {
                "> "
            } else {
                "  "
            };
            lines.push(Line::from(vec![
                Span::raw(cursor),
                Span::styled(if selected { "[✓]" } else { "[ ]" }, text_styles.normal),
                Span::raw(" "),
                Span::styled(label.name.as_str(), text_styles.normal),
            ]));
        }
    }

    let selected_line_idx = dialog_state.item_selection + 1; // +1 for the header
    let viewport_height = area.height.saturating_sub(2) as usize;
    let scroll = if viewport_height > 0 {
        let s = scroll_offset_to_keep_visible(
            dialog_state.item_scroll.get(),
            selected_line_idx,
            viewport_height,
        );
        dialog_state.item_scroll.set(s);
        s
    } else {
        0
    };

    let section = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(if section_index == 2 {
                    accent.focused
                } else {
                    Style::default()
                }),
        )
        .scroll((scroll as u16, 0));
    frame.render_widget(section, area);
}

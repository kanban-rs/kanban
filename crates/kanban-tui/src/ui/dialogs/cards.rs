use crate::app::App;
use crate::components::*;
use crate::theme::ThemeToken;
use crate::ui::render_unavailable_panel;
use kanban_domain::LoadState;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub(crate) fn render_create_card_popup(app: &App, frame: &mut Frame) {
    let Some(board) = app.active_board() else {
        render_input_popup(
            frame,
            "Create New Task",
            "Task Title:",
            app.input.as_str(),
            app.input.cursor_byte_offset(),
            app.text_styles(),
        );
        return;
    };

    let sprint_visible = app.dialog_input.create_card_sprint_is_visible();
    let theme = app.theme();

    let border_and_margin = 6;
    let dialog_height = if sprint_visible {
        (frame.area().height * 60 / 100).max(18)
    } else {
        1 + 3 + 1 + border_and_margin
    };
    let area = crate::components::centered_rect_abs(60, dialog_height, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title("Create New Task")
        .borders(Borders::ALL)
        .style(Style::default().bg(theme.color(ThemeToken::PopupBg)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut constraints = vec![
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ];
    if sprint_visible {
        constraints.push(Constraint::Length(1));
        constraints.push(Constraint::Min(0));
    }
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(constraints)
        .split(inner);

    let title_focused = app.dialog_input.create_card_focus_is_title();
    let column_focused = app.dialog_input.create_card_focus_is_column();
    let sprint_focused = app.dialog_input.create_card_focus_is_sprint();
    let unfocused_border = theme.style(ThemeToken::DialogUnfocusedBorder);

    frame.render_widget(
        Paragraph::new("Task Title:").style(theme.style(ThemeToken::HighlightText)),
        chunks[0],
    );

    let input = Paragraph::new(app.input.as_str())
        .style(app.text_styles().normal)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(if title_focused {
                    app.accent_styles().focused
                } else {
                    unfocused_border
                }),
        );
    frame.render_widget(input, chunks[1]);
    if title_focused {
        let cursor_x = chunks[1].x + app.input.cursor_byte_offset() as u16 + 1;
        let cursor_y = chunks[1].y + 1;
        frame.set_cursor_position((cursor_x, cursor_y));
    }

    let column_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(8), Constraint::Min(0)])
        .split(chunks[2]);
    frame.render_widget(
        Paragraph::new("Column:").style(theme.style(ThemeToken::HighlightText)),
        column_chunks[0],
    );

    // The target column name must stay readable in both the editable (a
    // placeholder is pre-filled) and the read-only (the column was inferred)
    // states — it tells the user where the new card will land. Bold so it
    // reads as the destination rather than just another field.
    frame.render_widget(
        Paragraph::new(app.dialog_input.create_card_column_input.as_str())
            .style(app.text_styles().normal.add_modifier(Modifier::BOLD)),
        column_chunks[1],
    );
    if column_focused {
        let cursor_x = column_chunks[1].x
            + app
                .dialog_input
                .create_card_column_input
                .cursor_byte_offset() as u16;
        let cursor_y = column_chunks[1].y;
        frame.set_cursor_position((cursor_x, cursor_y));
    }

    if sprint_visible {
        frame.render_widget(
            Paragraph::new("Sprint:").style(theme.style(ThemeToken::HighlightText)),
            chunks[3],
        );

        let picker_block = Block::default()
            .borders(Borders::ALL)
            .border_style(if sprint_focused {
                app.accent_styles().focused
            } else {
                unfocused_border
            });
        let picker_inner = picker_block.inner(chunks[4]);
        frame.render_widget(picker_block, chunks[4]);
        match app.model.board_sprints_state(board.id) {
            LoadState::Loaded(sprints) => {
                app.dialog_input.create_card_sprint_picker.render(
                    frame,
                    picker_inner,
                    sprints,
                    board,
                    chrono::Utc::now(),
                    app.highlight_bg(),
                );
            }
            other => {
                render_unavailable_panel(frame, picker_inner, "Sprint", &other, app.text_styles())
            }
        }
    }
}

pub(crate) fn render_set_card_points_popup(app: &App, frame: &mut Frame) {
    render_input_popup(
        frame,
        "Set Points",
        "Points (1-5 or empty):",
        app.input.as_str(),
        app.input.cursor_byte_offset(),
        app.text_styles(),
    );
}

pub(crate) fn render_set_card_priority_popup(app: &App, frame: &mut Frame) {
    use crate::components::{PriorityDialog, SelectionDialog};
    let dialog = PriorityDialog;
    dialog.render(app, frame);
}

pub(crate) fn render_set_multiple_cards_priority_popup(app: &App, frame: &mut Frame) {
    use crate::components::{BulkPriorityDialog, SelectionDialog};
    let dialog = BulkPriorityDialog {
        count: app.multi_select.selected_cards.len(),
    };
    dialog.render(app, frame);
}

pub(crate) fn render_order_cards_popup(app: &App, frame: &mut Frame) {
    use crate::components::{SelectionDialog, SortFieldDialog};
    let dialog = SortFieldDialog;
    dialog.render(app, frame);
}

pub(crate) fn render_order_boards_popup(app: &App, frame: &mut Frame) {
    use crate::components::{BoardSortFieldDialog, SelectionDialog};
    let dialog = BoardSortFieldDialog;
    dialog.render(app, frame);
}

pub(crate) fn render_assign_sprint_popup(app: &App, frame: &mut Frame) {
    use crate::components::{SelectionDialog, SprintAssignDialog};
    let dialog = SprintAssignDialog;
    dialog.render(app, frame);
}

pub(crate) fn render_assign_multiple_cards_popup(app: &App, frame: &mut Frame) {
    let theme = app.theme();
    let area = centered_rect(60, 50, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(format!(
            "Assign {} Cards to Sprint",
            app.multi_select.selected_cards.len()
        ))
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
        other => render_unavailable_panel(frame, chunks[1], "Sprint", &other, app.text_styles()),
    }
}

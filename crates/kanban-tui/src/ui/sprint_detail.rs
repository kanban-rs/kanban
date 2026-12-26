use crate::app::App;
use crate::components::*;
use crate::theme::*;
use crate::ui::render_unavailable_panel;
use kanban_domain::Model;
use kanban_domain::{LoadState, Sprint, SprintStatus};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub(super) fn render_sprint_detail_view(app: &mut App, frame: &mut Frame, area: Rect) {
    let Some(active_sprint_id) = app.selection.active_sprint_id else {
        return;
    };
    let sprint = match app.model.sprint_by_id_state(active_sprint_id) {
        LoadState::Loaded(s) => s.clone(),
        other => {
            render_unavailable_panel(frame, area, "Sprint", &other, app.text_styles());
            return;
        }
    };
    let board = match app.active_board().cloned() {
        Some(b) => b,
        None => return,
    };

    if sprint.status == SprintStatus::Completed {
        render_sprint_detail_with_tasks(app, frame, area, &sprint, &board);
    } else {
        render_sprint_detail_metadata(app, frame, area, &sprint, &board);
    }
}

fn render_sprint_detail_metadata(
    app: &mut App,
    frame: &mut Frame,
    area: Rect,
    sprint: &Sprint,
    board: &kanban_domain::Board,
) {
    let mut lines = vec![];
    let text_styles = app.text_styles();
    lines.extend(sprint_header_lines(sprint, board, text_styles));
    lines.extend(sprint_date_lines(sprint, text_styles));
    lines.push(Line::from(""));
    lines.extend(sprint_card_assignment_lines(app, sprint, board));
    lines.push(Line::from(""));
    lines.extend(sprint_prefix_lines(sprint, text_styles));
    lines.extend(sprint_timestamp_lines(sprint, app.text_styles()));

    let content = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(app.accent_styles().focused)
            .title("Sprint Details"),
    );
    frame.render_widget(content, area);
}

fn sprint_header_lines(
    sprint: &Sprint,
    board: &kanban_domain::Board,
    text_styles: crate::theme::TextStyles,
) -> Vec<Line<'static>> {
    let sprint_name = sprint.formatted_name(board, None);
    let mut lines = vec![
        metadata_line_styled("Sprint", sprint_name, bold_highlight(), text_styles),
        Line::from(""),
        metadata_line_styled(
            "Status",
            format!("{:?}", sprint.status),
            sprint_status_style(sprint.status),
            text_styles,
        ),
        metadata_line(
            "Sprint Number",
            sprint.sprint_number.to_string(),
            text_styles,
        ),
    ];
    if let Some(name) = sprint.get_name(board) {
        lines.push(metadata_line("Name", name.to_string(), text_styles));
    }
    lines
}

fn sprint_date_lines(sprint: &Sprint, text_styles: crate::theme::TextStyles) -> Vec<Line<'static>> {
    let theme = Theme::dark();
    let mut lines = vec![];
    if let Some(start) = sprint.start_date {
        lines.push(metadata_line(
            "Start Date",
            start.format("%Y-%m-%d %H:%M UTC").to_string(),
            text_styles,
        ));
    }
    if let Some(end) = sprint.end_date {
        let end_style = if sprint.is_ended(chrono::Utc::now()) {
            theme.style(ThemeToken::Error)
        } else {
            text_styles.normal
        };
        lines.push(metadata_line_styled(
            "End Date",
            end.format("%Y-%m-%d %H:%M UTC").to_string(),
            end_style,
            text_styles,
        ));
    }
    lines
}

fn sprint_card_assignment_lines(
    app: &App,
    sprint: &Sprint,
    board: &kanban_domain::Board,
) -> Vec<Line<'static>> {
    let card_count = app
        .controller
        .live_cards()
        .loaded()
        .copied()
        .unwrap_or(&[])
        .iter()
        .filter(|c| c.sprint_id == Some(sprint.id))
        .count();
    let text_styles = app.text_styles();
    let mut lines = vec![metadata_line_styled(
        "Cards Assigned",
        card_count.to_string(),
        app.theme()
            .style(ThemeToken::FieldLabel)
            .add_modifier(Modifier::BOLD),
        text_styles,
    )];
    if board.active_sprint_id == Some(sprint.id) {
        lines.push(metadata_line_styled(
            "Active Sprint",
            "Yes",
            active_item(),
            text_styles,
        ));
    }
    lines
}

fn sprint_prefix_lines(
    sprint: &Sprint,
    text_styles: crate::theme::TextStyles,
) -> Vec<Line<'static>> {
    let mut lines = vec![];
    if let Some(prefix) = &sprint.prefix {
        lines.push(metadata_line_styled(
            "Sprint Prefix",
            prefix.clone(),
            active_item(),
            text_styles,
        ));
    }
    if let Some(prefix) = &sprint.card_prefix {
        lines.push(metadata_line_styled(
            "Card Prefix Override",
            prefix.clone(),
            active_item(),
            text_styles,
        ));
    }
    if sprint.prefix.is_some() || sprint.card_prefix.is_some() {
        lines.push(Line::from(""));
    }
    lines
}

fn sprint_timestamp_lines(
    sprint: &Sprint,
    text_styles: crate::theme::TextStyles,
) -> Vec<Line<'static>> {
    vec![
        metadata_line_styled(
            "Created",
            sprint.created_at.format("%Y-%m-%d %H:%M UTC").to_string(),
            text_styles.secondary,
            text_styles,
        ),
        metadata_line_styled(
            "Updated",
            sprint.updated_at.format("%Y-%m-%d %H:%M UTC").to_string(),
            text_styles.secondary,
            text_styles,
        ),
    ]
}

pub(super) fn render_sprint_detail_with_tasks(
    app: &mut App,
    frame: &mut Frame,
    area: Rect,
    sprint: &Sprint,
    board: &kanban_domain::Board,
) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let uncompleted_focused = app.sprint_view.panel == crate::app::SprintTaskPanel::Uncompleted;
    let completed_focused = app.sprint_view.panel == crate::app::SprintTaskPanel::Completed;

    let uncompleted_viewport = chunks[0].height.saturating_sub(2) as usize;
    let completed_viewport = chunks[1].height.saturating_sub(2) as usize;
    app.sprint_view
        .sync_scroll(uncompleted_viewport, completed_viewport);

    render_sprint_task_panel_with_selection(
        app,
        frame,
        chunks[0],
        sprint,
        board,
        &app.sprint_view.uncompleted_cards,
        "Uncompleted",
        uncompleted_focused,
    );

    render_sprint_task_panel_with_selection(
        app,
        frame,
        chunks[1],
        sprint,
        board,
        &app.sprint_view.completed_cards,
        "Completed",
        completed_focused,
    );
}

fn calculate_task_panel_points(task_list: &kanban_view::card_list::CardList, model: &Model) -> u32 {
    let filtered: Vec<&kanban_domain::Card> = task_list
        .cards
        .iter()
        .filter_map(|card_id| model.card_by_id_state(*card_id).loaded().copied())
        .collect();
    kanban_domain::calculate_points(&filtered)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_sprint_task_panel_with_selection(
    app: &App,
    frame: &mut Frame,
    area: Rect,
    _sprint: &Sprint,
    board: &kanban_domain::Board,
    task_list: &kanban_view::card_list::CardList,
    title_suffix: &str,
    is_focused: bool,
) {
    let mut lines = vec![];
    let selected_idx = task_list.get_selected_index();
    let highlight_bg = app.highlight_bg();
    let text_styles = app.text_styles();

    if task_list.is_empty() {
        lines.push(Line::from(Span::styled(
            "  (no tasks)",
            app.text_styles().secondary,
        )));
    } else {
        let viewport_height = area.height.saturating_sub(2) as usize;
        let render_info = task_list.get_render_info(viewport_height);

        lines.extend(crate::scroll_indicators::render_above_indicator(
            render_info.show_above_indicator,
            render_info.cards_above_count,
            "Task",
        ));

        let board_sprints_view = app.board_sprints_view(board.id);
        let sprints = board_sprints_view.loaded_or_empty();
        let sprints_tier = SprintTier::from_state(&board_sprints_view);

        for card_idx in &render_info.visible_card_indices {
            if let Some(card_id) = task_list.cards.get(*card_idx) {
                if let Some(card) = app.model.card_by_id_state(*card_id).loaded().copied() {
                    let is_selected = selected_idx == Some(*card_idx) && is_focused;
                    let animation_type = app
                        .animation
                        .animating
                        .get(&card.id)
                        .map(|a| a.animation_type);
                    let line = render_card_list_item(CardListItemConfig {
                        card,
                        board,
                        sprints,
                        sprints_tier,
                        is_selected,
                        is_focused,
                        highlight_bg,
                        text_styles,
                        is_multi_selected: false,
                        show_sprint_name: false,
                        animation_type,
                        search_query: None,
                    });
                    lines.push(line);
                }
            }
        }

        lines.extend(crate::scroll_indicators::render_below_indicator(
            render_info.show_below_indicator,
            render_info.cards_below_count,
            "Task",
        ));
    }

    let points = calculate_task_panel_points(task_list, &app.model);

    lines.push(Line::from(Span::styled(
        format!("Points: {}", points),
        app.theme()
            .style(ThemeToken::FieldLabel)
            .add_modifier(Modifier::BOLD),
    )));

    let border_style = if is_focused {
        app.accent_styles().focused
    } else {
        app.theme().style(ThemeToken::SecondaryText)
    };

    let content = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style)
            .title(format!("{} ({})", title_suffix, task_list.len())),
    );
    frame.render_widget(content, area);
}

use crate::app::{App, CardFocus};
use crate::components::*;
use crate::theme::*;
use crate::ui::load_state_body;
use kanban_domain::{DependencyGraph, LoadState};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};
use uuid::Uuid;

const RELATIONSHIP_BOX_HEIGHT: u16 = 7;
const RELATIONSHIP_VIEWPORT_BORDER_HEIGHT: usize = 2;

fn graph_load_marker(
    state: &LoadState<DependencyGraph>,
    text_styles: crate::theme::TextStyles,
) -> Option<Line<'static>> {
    match state {
        LoadState::Loaded(_) => None,
        LoadState::NotLoaded => Some(Line::from(Span::styled(
            "  Relationships not loaded yet",
            text_styles.secondary,
        ))),
        LoadState::Missing => Some(Line::from(Span::styled(
            "  Relationships not found",
            text_styles.secondary,
        ))),
        LoadState::Failed(e) => Some(Line::from(Span::styled(
            format!("  Relationships failed to load: {e}"),
            error_text(),
        ))),
    }
}

pub(super) fn render_relationship_boxes(
    app: &App,
    frame: &mut Frame,
    area: Rect,
    parents: &[Uuid],
    children: &[Uuid],
    child_count: usize,
    graph_marker: Option<Line<'static>>,
) {
    if let Some(marker) = graph_marker {
        let config = FieldSectionConfig::new("Relationships").with_accent(app.accent_styles());
        let widget = Paragraph::new(vec![marker]).block(config.block());
        frame.render_widget(widget, area);
        return;
    }

    let relationship_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let viewport_height =
        area.height
            .saturating_sub(RELATIONSHIP_VIEWPORT_BORDER_HEIGHT as u16) as usize;
    let highlight_bg = app.highlight_bg();

    // Render Parents section
    let parents_config = FieldSectionConfig::new("Parents")
        .with_focus_indicator("Parents [4]")
        .focused(app.focus.card_focus == CardFocus::Parents)
        .with_accent(app.accent_styles());
    let related_ids = [parents, children].concat();
    let related_cards = resolve_relationship_cards(&app.model, &related_ids);
    let parents_lines = render_relationship_section(
        parents,
        &related_cards,
        "Parents",
        app.focus.card_focus == CardFocus::Parents,
        &app.relationship.parents_list,
        viewport_height,
        highlight_bg,
        app.text_styles(),
    );
    let parents_widget = Paragraph::new(parents_lines).block(parents_config.block());
    frame.render_widget(parents_widget, relationship_chunks[0]);

    // Render Children section
    let children_title = format!("Children ({})", child_count);
    let children_title_focused = format!("Children ({}) [5]", child_count);
    let children_config = FieldSectionConfig::new(&children_title)
        .with_focus_indicator(&children_title_focused)
        .focused(app.focus.card_focus == CardFocus::Children)
        .with_accent(app.accent_styles());
    let children_lines = render_relationship_section(
        children,
        &related_cards,
        "Children",
        app.focus.card_focus == CardFocus::Children,
        &app.relationship.children_list,
        viewport_height,
        highlight_bg,
        app.text_styles(),
    );
    let children_widget = Paragraph::new(children_lines).block(children_config.block());
    frame.render_widget(children_widget, relationship_chunks[1]);
}

pub(super) fn render_card_detail_view(app: &App, frame: &mut Frame, area: Rect) {
    if let Some(card) = app.get_card_for_detail_view() {
        let card = &card;
        if let Some(board) = app.active_board() {
            {
                let has_sprint_logs = !card.sprint_logs.is_empty();
                let card_id = card.id;

                let graph_state = app.model.graph_state();
                let graph_marker = graph_load_marker(graph_state, app.text_styles());
                let (parents, children) = match graph_state.loaded() {
                    Some(graph) => (graph.parents(card_id), graph.children(card_id)),
                    None => (Vec::new(), Vec::new()),
                };
                let child_count = children.len();

                let constraints = vec![
                    Constraint::Length(5),                       // Title
                    Constraint::Length(6),                       // Metadata
                    Constraint::Min(5),                          // Description
                    Constraint::Length(RELATIONSHIP_BOX_HEIGHT), // Relationships
                ];

                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(constraints)
                    .split(area);

                // Render title section
                let title_config = FieldSectionConfig::new("Task Title")
                    .with_focus_indicator("Task Title [1]")
                    .focused(app.focus.card_focus == CardFocus::Title)
                    .with_accent(app.accent_styles());
                let title = Paragraph::new(build_title_lines(card))
                    .style(bold_highlight())
                    .block(title_config.block());
                frame.render_widget(title, chunks[0]);

                if has_sprint_logs {
                    let meta_chunks = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                        .split(chunks[1]);

                    // Render metadata
                    render_metadata_section(app, card, board, meta_chunks[0], frame);

                    // Render sprint logs
                    let sprint_logs_config =
                        FieldSectionConfig::new("Sprint History").with_accent(app.accent_styles());
                    let sprint_log_lines = build_sprint_logs_lines(card, app.text_styles());
                    let sprint_logs =
                        Paragraph::new(sprint_log_lines).block(sprint_logs_config.block());
                    frame.render_widget(sprint_logs, meta_chunks[1]);

                    // Render description
                    let desc_config = FieldSectionConfig::new("Description")
                        .with_focus_indicator("Description [3]")
                        .focused(app.focus.card_focus == CardFocus::Description)
                        .with_accent(app.accent_styles());
                    let desc_lines = build_description_lines(card, app.text_styles());
                    let desc = Paragraph::new(desc_lines).block(desc_config.block());
                    frame.render_widget(desc, chunks[2]);

                    // Render relationship boxes
                    render_relationship_boxes(
                        app,
                        frame,
                        chunks[3],
                        &parents,
                        &children,
                        child_count,
                        graph_marker.clone(),
                    );
                } else {
                    // Render metadata section
                    render_metadata_section(app, card, board, chunks[1], frame);

                    // Render description section
                    let desc_config = FieldSectionConfig::new("Description")
                        .with_focus_indicator("Description [3]")
                        .focused(app.focus.card_focus == CardFocus::Description)
                        .with_accent(app.accent_styles());
                    let desc_lines = build_description_lines(card, app.text_styles());
                    let desc = Paragraph::new(desc_lines).block(desc_config.block());
                    frame.render_widget(desc, chunks[2]);

                    // Render relationship boxes
                    render_relationship_boxes(
                        app,
                        frame,
                        chunks[3],
                        &parents,
                        &children,
                        child_count,
                        graph_marker,
                    );
                }
            }
        }
    }
}

fn render_metadata_section(
    app: &App,
    card: &kanban_domain::Card,
    board: &kanban_domain::Board,
    area: Rect,
    frame: &mut Frame,
) {
    let meta_config = FieldSectionConfig::new("Metadata")
        .with_focus_indicator("Metadata [2]")
        .focused(app.focus.card_focus == CardFocus::Metadata)
        .with_accent(app.accent_styles());
    let meta_lines = match app.model.board_sprints_state(board.id) {
        LoadState::Loaded(sprints) => build_metadata_lines(card, board, sprints, &app.app_config),
        other => load_state_body("Sprints", &other, app.text_styles())
            .into_iter()
            .collect(),
    };
    let meta = Paragraph::new(meta_lines).block(meta_config.block());
    frame.render_widget(meta, area);
}

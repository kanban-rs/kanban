use crate::app::App;
use crate::components::centered_rect;
use kanban_view::ListComponent;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_manage_parents_popup(app: &mut App, frame: &mut Frame) {
    render_relationship_popup(app, frame, "Set Parents");
}

pub fn render_manage_children_popup(app: &mut App, frame: &mut Frame) {
    render_relationship_popup(app, frame, "Set Children");
}

fn render_relationship_popup(app: &mut App, frame: &mut Frame, title: &str) {
    let area = centered_rect(60, 70, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .style(Style::default().bg(Color::Black));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    render_relationship_search_box(app, frame, chunks[0]);
    render_relationship_card_list(app, frame, chunks[1]);
    render_relationship_instructions(app, frame, chunks[2]);
}

fn render_relationship_search_box(app: &App, frame: &mut Frame, area: ratatui::layout::Rect) {
    let search_border_style = if app.relationship.search_active {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Gray)
    };
    let search_block = Block::default()
        .title("Search")
        .borders(Borders::ALL)
        .border_style(search_border_style);

    let search_text: Line = if app.relationship.search_active {
        Line::from(vec![
            Span::styled(&app.relationship.search, Style::default().fg(Color::White)),
            Span::styled("_", Style::default().fg(Color::Yellow)),
        ])
    } else if app.relationship.search.is_empty() {
        Line::from(Span::styled(
            "/ to search",
            Style::default().fg(Color::DarkGray),
        ))
    } else {
        Line::from(Span::styled(
            &app.relationship.search,
            Style::default().fg(Color::White),
        ))
    };

    let search = Paragraph::new(search_text).block(search_block);
    frame.render_widget(search, area);
}

fn render_relationship_card_list(app: &mut App, frame: &mut Frame, area: ratatui::layout::Rect) {
    let highlight_bg = app.highlight_bg();
    let filtered_cards: Vec<_> = if app.relationship.search.is_empty() {
        app.relationship.card_ids.clone()
    } else {
        let search_lower = app.relationship.search.to_lowercase();
        app.relationship
            .card_ids
            .iter()
            .filter(|card_id| {
                app.model
                    .card_by_id_state(**card_id)
                    .loaded()
                    .copied()
                    .map(|c| c.title.to_lowercase().contains(&search_lower))
                    .unwrap_or(false)
            })
            .copied()
            .collect()
    };

    if filtered_cards.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No eligible cards found",
                Style::default().fg(Color::DarkGray),
            ))),
            area,
        );
        return;
    }

    fit_popup_selection_into_view(
        &mut app.relationship.popup_list,
        filtered_cards.len(),
        area.height as usize,
    );

    let popup_list = &app.relationship.popup_list;
    let viewport = popup_list.get_adjusted_viewport_height(area.height as usize);
    let page_info = popup_list.get_render_info(viewport);
    let selected_idx = popup_list.get_selected_index();

    let mut lines = vec![];
    lines.extend(crate::scroll_indicators::render_above_indicator(
        page_info.show_above_indicator,
        page_info.items_above,
        "card",
    ));

    for idx in &page_info.visible_indices {
        let Some(card_id) = filtered_cards.get(*idx) else {
            continue;
        };
        let Some(card) = app.model.card_by_id_state(*card_id).loaded().copied() else {
            continue;
        };
        let is_selected = selected_idx == Some(*idx);
        let is_checked = app.relationship.selected.contains(card_id);

        let checkbox = if is_checked { "[✓]" } else { "[ ]" };

        let style = if is_selected {
            Style::default().fg(Color::White).bg(highlight_bg)
        } else if is_checked {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::White)
        };

        lines.push(Line::from(Span::styled(
            format!("{} {}", checkbox, card.title),
            style,
        )));
    }

    lines.extend(crate::scroll_indicators::render_below_indicator(
        page_info.show_below_indicator,
        page_info.items_below,
        "card",
    ));

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No eligible cards found",
            Style::default().fg(Color::DarkGray),
        )));
    }

    frame.render_widget(Paragraph::new(lines), area);
}

fn fit_popup_selection_into_view(
    popup_list: &mut ListComponent,
    filtered_count: usize,
    raw_height: usize,
) {
    let had_selection = popup_list.get_selected_index().is_some();
    popup_list.update_item_count(filtered_count);
    if !had_selection {
        popup_list.selection.clear();
    }
    // Two passes because an indicator appearing after the first pass changes
    // the adjusted height the selection must stay visible within.
    let h0 = popup_list.get_adjusted_viewport_height(raw_height);
    popup_list.ensure_selected_visible(h0);
    let h1 = popup_list.get_adjusted_viewport_height(raw_height);
    if h1 != h0 {
        popup_list.ensure_selected_visible(h1);
    }
}

fn render_relationship_instructions(app: &App, frame: &mut Frame, area: ratatui::layout::Rect) {
    let instructions_text = if app.relationship.search_active {
        "Type to search | Enter/Esc: exit search"
    } else {
        "j/k: navigate | Space: toggle | /: search | Esc: close"
    };
    let instructions =
        Paragraph::new(instructions_text).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(instructions, area);
}

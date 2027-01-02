use crate::app::relationship::relationship_cards_matching_search;
use crate::app::App;
use crate::components::popup_list::{render_popup_list, PopupListConfig};
use crate::components::render_popup_with_block;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_manage_parents_popup(app: &mut App, frame: &mut Frame) {
    render_relationship_popup(app, frame, "Set Parents");
}

pub fn render_manage_children_popup(app: &mut App, frame: &mut Frame) {
    render_relationship_popup(app, frame, "Set Children");
}

fn render_relationship_popup(app: &mut App, frame: &mut Frame, title: &str) {
    let inner = render_popup_with_block(frame, title, 60, 70, app.accent_styles().focused);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(inner);

    render_relationship_search_box(app, frame, chunks[0]);

    let highlight_bg = app.highlight_bg();
    let filtered_cards = relationship_cards_matching_search(
        &app.model,
        &app.relationship.card_ids,
        &app.relationship.search,
    );
    let cards: Vec<_> = filtered_cards
        .iter()
        .map(|id| app.model.card_by_id_state(*id).loaded().copied())
        .collect();
    let checked = app.relationship.selected.clone();
    let hint = if app.relationship.search_active {
        "Type to search | Enter/Esc: exit search"
    } else {
        "j/k: navigate | Space: toggle | /: search | Esc: close"
    };

    render_popup_list(
        frame,
        chunks[1],
        &mut app.relationship.popup_list,
        filtered_cards.len(),
        PopupListConfig {
            noun: "card",
            hint: Some(hint),
            empty_message: Some("No eligible cards found"),
        },
        |idx, is_selected| {
            let card = cards.get(idx).and_then(|c| c.as_ref())?;
            let card_id = filtered_cards[idx];
            let is_checked = checked.contains(&card_id);
            let checkbox = if is_checked { "[✓]" } else { "[ ]" };
            let style = if is_selected {
                Style::default().fg(Color::White).bg(highlight_bg)
            } else if is_checked {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::White)
            };
            Some(Line::from(Span::styled(
                format!("{} {}", checkbox, card.title),
                style,
            )))
        },
    );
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

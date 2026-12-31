use crate::components::ListItemConfig;
use crate::theme::*;
use kanban_domain::Card;
use kanban_domain::Model;
use kanban_view::ListComponent;
use ratatui::style::{Color, Modifier};
use ratatui::text::{Line, Span};
use uuid::Uuid;

/// Clone the cards named by `card_ids`, in order. An id with no matching card
/// in `model` is omitted, exactly as [`render_relationship_section`] treats an
/// id it cannot resolve. Resolution is by id over the unified live+archived
/// collection and is not scoped to any board.
pub fn resolve_relationship_cards(model: &Model, card_ids: &[Uuid]) -> Vec<Card> {
    card_ids
        .iter()
        .filter_map(|id| model.card_by_id_state(*id).loaded().copied().cloned())
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn render_relationship_section(
    card_ids: &[Uuid],
    cards: &[Card],
    title: &str,
    is_focused: bool,
    list_component: &ListComponent,
    viewport_height: usize,
    highlight_bg: Color,
    text_styles: TextStyles,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line> = Vec::new();

    if card_ids.is_empty() {
        // Empty case
        let empty_text = match title {
            "Parents" => "No parents",
            "Children" => "No children",
            _ => "No items",
        };
        lines.push(Line::from(Span::styled(empty_text, text_styles.secondary)));
    } else {
        // Get page info for scrolling
        let page_info = list_component.get_render_info(viewport_height);

        // Above indicator
        lines.extend(crate::scroll_indicators::render_above_indicator(
            page_info.show_above_indicator,
            page_info.items_above,
            "item",
        ));

        // Render visible items
        for &idx in &page_info.visible_indices {
            if let Some(&card_id) = card_ids.get(idx) {
                if let Some(card) = cards.iter().find(|c| c.id == card_id) {
                    let is_selected = list_component.selection.get() == Some(idx);

                    let config = ListItemConfig::new(highlight_bg, text_styles)
                        .selected(is_selected)
                        .focused(is_selected && is_focused);

                    let style = config.item_style();

                    let title_style = if card.is_completed() {
                        style
                            .patch(text_styles.secondary)
                            .add_modifier(Modifier::CROSSED_OUT)
                    } else {
                        style
                    };

                    let line = Line::from(vec![
                        Span::styled("→ ", text_styles.secondary),
                        Span::styled(card.title.clone(), title_style),
                    ]);
                    lines.push(line);
                }
            }
        }

        // Below indicator
        lines.extend(crate::scroll_indicators::render_below_indicator(
            page_info.show_below_indicator,
            page_info.items_below,
            "item",
        ));
    }

    // Pad to viewport_height with blank lines
    while lines.len() < viewport_height {
        lines.push(Line::from(""));
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::render_relationship_section;
    use crate::theme::{text_styles, SELECTED_BG};
    use kanban_core::AppConfig;
    use kanban_domain::{Card, CardStatus};
    use kanban_view::ListComponent;
    use ratatui::style::Modifier;
    use uuid::Uuid;

    fn title_style<'a>(
        lines: &'a [ratatui::text::Line<'static>],
        title: &str,
    ) -> &'a ratatui::text::Span<'static> {
        lines
            .iter()
            .flat_map(|line| line.spans.iter())
            .find(|span| span.content == title)
            .expect("title span not found in rendered lines")
    }

    fn make_card(title: &str, status: CardStatus) -> Card {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), title, 0);
        card.update_status(status);
        card
    }

    fn render_pair() -> Vec<ratatui::text::Line<'static>> {
        let done = make_card("done-child", CardStatus::Done);
        let open = make_card("open-child", CardStatus::Todo);
        let card_ids = [done.id, open.id];
        let cards = [done, open];

        let mut list = ListComponent::new(false);
        list.update_item_count(card_ids.len());

        render_relationship_section(
            &card_ids,
            &cards,
            "Children",
            false,
            &list,
            10,
            SELECTED_BG,
            text_styles(&AppConfig::default()),
        )
    }

    #[test]
    fn test_render_relationship_section_done_card_title_is_crossed_out_and_greyed() {
        let lines = render_pair();
        let styles = text_styles(&AppConfig::default());

        assert!(
            title_style(&lines, "done-child")
                .style
                .add_modifier
                .contains(Modifier::CROSSED_OUT),
            "done card title should be struck through"
        );
        assert_eq!(
            title_style(&lines, "done-child").style.fg,
            styles.secondary.fg,
            "done card title should be greyed out like the main list"
        );
    }

    #[test]
    fn test_render_relationship_section_not_done_card_title_has_no_modifier() {
        let lines = render_pair();
        let styles = text_styles(&AppConfig::default());

        assert!(
            !title_style(&lines, "open-child")
                .style
                .add_modifier
                .contains(Modifier::CROSSED_OUT),
            "non-done card title must not be struck through"
        );
        assert_eq!(
            title_style(&lines, "open-child").style.fg,
            styles.normal.fg,
            "non-done card title keeps the normal text color"
        );
    }
}

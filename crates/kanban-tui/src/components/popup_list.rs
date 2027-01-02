use kanban_view::ListComponent;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub struct PopupListConfig<'a> {
    pub noun: &'a str,
    pub hint: Option<&'a str>,
    pub empty_message: Option<&'a str>,
}

pub fn render_popup_list(
    frame: &mut Frame,
    area: Rect,
    popup_list: &mut ListComponent,
    item_count: usize,
    config: PopupListConfig,
    render_row: impl Fn(usize, bool) -> Option<Line<'static>>,
) {
    let (list_area, hint_area) = if config.hint.is_some() {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(area);
        (chunks[0], Some(chunks[1]))
    } else {
        (area, None)
    };

    let mut lines: Vec<Line> = vec![];
    if item_count > 0 {
        let had_selection = popup_list.get_selected_index().is_some();
        popup_list.update_item_count(item_count);
        if !had_selection {
            popup_list.selection.clear();
        }
        // Two passes because an indicator appearing after the first pass
        // changes the adjusted height the selection must stay visible within.
        let h0 = popup_list.get_adjusted_viewport_height(list_area.height as usize);
        popup_list.ensure_selected_visible(h0);
        let h1 = popup_list.get_adjusted_viewport_height(list_area.height as usize);
        if h1 != h0 {
            popup_list.ensure_selected_visible(h1);
        }

        let viewport = popup_list.get_adjusted_viewport_height(list_area.height as usize);
        let page_info = popup_list.get_render_info(viewport);
        let selected_idx = popup_list.get_selected_index();
        let indicator_style = Style::default().fg(Color::Gray);

        lines.extend(crate::scroll_indicators::render_above_indicator_styled(
            page_info.show_above_indicator,
            page_info.items_above,
            config.noun,
            indicator_style,
        ));

        for idx in &page_info.visible_indices {
            if let Some(line) = render_row(*idx, selected_idx == Some(*idx)) {
                lines.push(line);
            }
        }

        lines.extend(crate::scroll_indicators::render_below_indicator_styled(
            page_info.show_below_indicator,
            page_info.items_below,
            config.noun,
            indicator_style,
        ));
    }

    if lines.is_empty() {
        if let Some(msg) = config.empty_message {
            lines.push(Line::from(Span::styled(
                msg,
                Style::default().fg(Color::DarkGray),
            )));
        }
    }

    frame.render_widget(Paragraph::new(lines), list_area);

    if let (Some(hint), Some(hint_area)) = (config.hint, hint_area) {
        frame.render_widget(
            Paragraph::new(hint).style(Style::default().fg(Color::Gray)),
            hint_area,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanban_view::ListComponent;
    use ratatui::{backend::TestBackend, style::Color, Terminal};

    fn row(idx: usize, _selected: bool) -> Option<Line<'static>> {
        Some(Line::from(format!("item-{idx}")))
    }

    fn render(
        item_count: usize,
        navigate: usize,
        height: u16,
        config: PopupListConfig,
    ) -> ratatui::buffer::Buffer {
        let mut popup_list = ListComponent::new(false);
        popup_list.update_item_count(item_count);
        for _ in 0..navigate {
            popup_list.navigate_down();
        }
        let backend = TestBackend::new(40, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_popup_list(
                    frame,
                    frame.area(),
                    &mut popup_list,
                    item_count,
                    config,
                    row,
                );
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn buffer_text(buffer: &ratatui::buffer::Buffer) -> String {
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
            }
            text.push('\n');
        }
        text
    }

    fn test_config() -> PopupListConfig<'static> {
        PopupListConfig {
            noun: "card",
            hint: None,
            empty_message: Some("No eligible cards found"),
        }
    }

    #[test]
    fn test_popup_list_renders_all_rows_without_indicators_when_everything_fits() {
        let buffer = render(3, 0, 20, test_config());
        let text = buffer_text(&buffer);
        assert!(text.contains("item-0"), "output was:\n{text}");
        assert!(text.contains("item-1"), "output was:\n{text}");
        assert!(text.contains("item-2"), "output was:\n{text}");
        assert!(!text.contains("above"), "output was:\n{text}");
        assert!(!text.contains("below"), "output was:\n{text}");
    }

    #[test]
    fn test_popup_list_shows_above_and_below_indicators_with_the_caller_noun() {
        let buffer = render(30, 25, 20, test_config());
        let text = buffer_text(&buffer);
        assert!(text.contains("above"), "output was:\n{text}");
        assert!(text.contains("below"), "output was:\n{text}");
        assert!(
            text.contains("card"),
            "the noun must come from the config; output was:\n{text}"
        );
    }

    #[test]
    fn test_popup_list_keeps_the_selected_row_visible_after_navigating_past_the_viewport() {
        let buffer = render(30, 25, 20, test_config());
        let text = buffer_text(&buffer);
        assert!(text.contains("item-25"), "output was:\n{text}");
        assert!(
            !text.contains("item-0"),
            "rows scrolled above must not render; output was:\n{text}"
        );
    }

    #[test]
    fn test_popup_list_renders_the_empty_message_when_there_are_no_items() {
        let buffer = render(0, 0, 20, test_config());
        let text = buffer_text(&buffer);
        assert!(
            text.contains("No eligible cards found"),
            "output was:\n{text}"
        );
    }

    #[test]
    fn test_popup_list_resyncs_the_count_and_drops_an_out_of_range_selection() {
        let mut popup_list = ListComponent::new(false);
        popup_list.update_item_count(10);
        popup_list.jump_to(9);
        assert_eq!(popup_list.get_selected_index(), Some(9));

        let backend = TestBackend::new(40, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_popup_list(frame, frame.area(), &mut popup_list, 3, test_config(), row);
            })
            .unwrap();

        assert_eq!(
            popup_list.get_selected_index(),
            Some(2),
            "a selection past the new count must clamp to the last item"
        );
    }

    #[test]
    fn test_popup_list_does_not_auto_select_when_nothing_was_selected_before() {
        let mut popup_list = ListComponent::new(false);
        let backend = TestBackend::new(40, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_popup_list(frame, frame.area(), &mut popup_list, 5, test_config(), row);
            })
            .unwrap();

        assert_eq!(
            popup_list.get_selected_index(),
            None,
            "rendering must not resurrect a selection that was never made"
        );
    }

    #[test]
    fn test_popup_list_renders_the_hint_line_in_a_reliably_visible_color() {
        let config = PopupListConfig {
            noun: "card",
            hint: Some("j/k: navigate"),
            empty_message: Some("No eligible cards found"),
        };
        let buffer = render(3, 0, 20, config);

        let mut hint_style = None;
        for y in 0..buffer.area.height {
            let mut row_text = String::new();
            for x in 0..buffer.area.width {
                row_text.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
            }
            if let Some(idx) = row_text.find("j/k: navigate") {
                let x = row_text[..idx].chars().count() as u16;
                hint_style = buffer.cell((x, y)).and_then(|c| c.style().fg);
                break;
            }
        }
        assert_eq!(
            hint_style,
            Some(Color::Gray),
            "the hint line must render in a color visible on the popup background"
        );
    }
}

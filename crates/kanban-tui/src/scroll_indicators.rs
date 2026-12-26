use crate::theme::{Theme, ThemeToken};
use kanban_view::scroll_indicators::{scroll_indicator, ScrollDirection, ScrollIndicator};
use ratatui::text::{Line, Span};

/// Format a `kanban-view` scroll indicator as the TUI's indicator line text,
/// e.g. `"  2 Tasks above"`. The two leading spaces align the message with the
/// indented list items above and below it.
pub fn indicator_text(indicator: &ScrollIndicator, label: &str) -> String {
    let plural = if indicator.is_plural() { "s" } else { "" };
    let direction = match indicator.direction {
        ScrollDirection::Above => "above",
        ScrollDirection::Below => "below",
    };
    format!("  {} {}{} {}", indicator.count, label, plural, direction)
}

fn render_indicator<'a>(
    show: bool,
    count: usize,
    direction: ScrollDirection,
    label: &str,
) -> Option<Line<'a>> {
    scroll_indicator(show, count, direction).map(|indicator| {
        Line::from(Span::styled(
            indicator_text(&indicator, label),
            Theme::dark().style(ThemeToken::SecondaryText),
        ))
    })
}

/// Render an "N items above" indicator line, or `None` if not shown.
pub fn render_above_indicator<'a>(show: bool, count: usize, label: &str) -> Option<Line<'a>> {
    render_indicator(show, count, ScrollDirection::Above, label)
}

/// Render an "N items below" indicator line, or `None` if not shown.
pub fn render_below_indicator<'a>(show: bool, count: usize, label: &str) -> Option<Line<'a>> {
    render_indicator(show, count, ScrollDirection::Below, label)
}

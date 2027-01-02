use kanban_view::scroll_indicators::{scroll_indicator, ScrollDirection, ScrollIndicator};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

/// Format a `kanban-view` scroll indicator as the TUI's indicator line text,
/// e.g. `"  2 Tasks above"`. The two leading spaces align the message with the
/// indented list items above and below it.
pub fn indicator_text(indicator: &ScrollIndicator, label: &str) -> String {
    let noun = if indicator.is_plural() {
        pluralize(label)
    } else {
        label.to_string()
    };
    let direction = match indicator.direction {
        ScrollDirection::Above => "above",
        ScrollDirection::Below => "below",
    };
    format!("  {} {} {}", indicator.count, noun, direction)
}

fn pluralize(noun: &str) -> String {
    match noun.strip_suffix('y') {
        Some(stem) => format!("{stem}ies"),
        None => format!("{noun}s"),
    }
}

fn render_indicator<'a>(
    show: bool,
    count: usize,
    direction: ScrollDirection,
    label: &str,
    style: Style,
) -> Option<Line<'a>> {
    scroll_indicator(show, count, direction)
        .map(|indicator| Line::from(Span::styled(indicator_text(&indicator, label), style)))
}

/// Render an "N items above" indicator line, or `None` if not shown.
pub fn render_above_indicator<'a>(show: bool, count: usize, label: &str) -> Option<Line<'a>> {
    render_indicator(
        show,
        count,
        ScrollDirection::Above,
        label,
        Style::default().fg(Color::DarkGray),
    )
}

/// Like [`render_above_indicator`], but with an explicit style for callers
/// whose background makes the default de-emphasized color unreadable.
pub fn render_above_indicator_styled<'a>(
    show: bool,
    count: usize,
    label: &str,
    style: Style,
) -> Option<Line<'a>> {
    render_indicator(show, count, ScrollDirection::Above, label, style)
}

/// Render an "N items below" indicator line, or `None` if not shown.
pub fn render_below_indicator<'a>(show: bool, count: usize, label: &str) -> Option<Line<'a>> {
    render_indicator(
        show,
        count,
        ScrollDirection::Below,
        label,
        Style::default().fg(Color::DarkGray),
    )
}

/// Like [`render_below_indicator`], but with an explicit style for callers
/// whose background makes the default de-emphasized color unreadable.
pub fn render_below_indicator_styled<'a>(
    show: bool,
    count: usize,
    label: &str,
    style: Style,
) -> Option<Line<'a>> {
    render_indicator(show, count, ScrollDirection::Below, label, style)
}

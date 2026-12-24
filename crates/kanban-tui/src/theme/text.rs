use super::colors::{LABEL_TEXT, NORMAL_TEXT};
use kanban_core::AppConfig;
use ratatui::style::Style;

/// Resolved text styles for one frame, derived purely from [`AppConfig`].
/// `normal` is primary text; `secondary` is de-emphasized text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStyles {
    pub normal: Style,
    pub secondary: Style,
}

/// Pure resolution of the configured text colors against [`AppConfig`]:
/// unset, empty, or invalid values fall back to the built-in defaults
/// (`NORMAL_TEXT` / `LABEL_TEXT`), exactly like [`super::highlight_background`].
pub fn text_styles(config: &AppConfig) -> TextStyles {
    TextStyles {
        normal: Style::default().fg(config
            .text_color()
            .map(super::to_color)
            .unwrap_or(NORMAL_TEXT)),
        secondary: Style::default().fg(config
            .secondary_text_color()
            .map(super::to_color)
            .unwrap_or(LABEL_TEXT)),
    }
}

use super::colors::SELECTED_BG;
use super::{ColorOverrides, Theme, ThemeToken};
use kanban_core::{AppConfig, HexColor};
use ratatui::style::Color;

/// Re-export: canonical hex of the built-in default highlight
/// (single source of truth in kanban-service).
pub use kanban_service::config::DEFAULT_HIGHLIGHT_HEX;

pub fn to_color(color: HexColor) -> Color {
    Color::Rgb(color.r, color.g, color.b)
}

pub fn highlight_background(config: &AppConfig) -> Color {
    let theme = Theme::dark().with_overrides(ColorOverrides::from_config(config));
    theme.resolve_color(ThemeToken::SelectedBg)
}

pub fn default_highlight_background() -> Color {
    SELECTED_BG
}

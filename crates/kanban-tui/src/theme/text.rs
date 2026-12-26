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

/// The built-in default text styles, independent of any configuration.
/// Mirrors [`super::default_highlight_background`]; borders and other
/// built-in chrome pin to it so configured colors never leak into them.
pub fn default_text_styles() -> TextStyles {
    text_styles(&AppConfig::default())
}

/// Pure resolution of the configured text colors against [`AppConfig`]:
/// unset, empty, or invalid values fall back to the built-in defaults
/// (`NORMAL_TEXT` / `LABEL_TEXT`), exactly like [`super::highlight_background`].
pub fn text_styles(config: &AppConfig) -> TextStyles {
    TextStyles {
        normal: Style::default().fg(config
            .primary_text_color()
            .map(super::to_color)
            .unwrap_or(NORMAL_TEXT)),
        secondary: Style::default().fg(config
            .secondary_text_color()
            .map(super::to_color)
            .unwrap_or(LABEL_TEXT)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::colors::{LABEL_TEXT, NORMAL_TEXT};
    use ratatui::style::Color;

    #[test]
    fn test_default_text_styles_ignores_configuration() {
        let configured = AppConfig {
            primary_text_color: Some("#D8DEE9".to_string()),
            ..Default::default()
        };
        assert_eq!(default_text_styles(), text_styles(&AppConfig::default()));
        assert_ne!(
            default_text_styles().normal,
            text_styles(&configured).normal
        );
        assert_eq!(
            default_text_styles().normal,
            Style::default().fg(NORMAL_TEXT)
        );
    }

    #[test]
    fn test_text_styles_falls_back_to_built_in_defaults_when_unset() {
        let styles = text_styles(&AppConfig::default());
        assert_eq!(styles.normal, Style::default().fg(NORMAL_TEXT));
        assert_eq!(styles.secondary, Style::default().fg(LABEL_TEXT));
    }

    #[test]
    fn test_text_styles_uses_the_configured_normal_color() {
        let config = AppConfig {
            primary_text_color: Some("#D8DEE9".to_string()),
            ..Default::default()
        };
        let styles = text_styles(&config);
        assert_eq!(
            styles.normal,
            Style::default().fg(Color::Rgb(0xD8, 0xDE, 0xE9))
        );
        assert_eq!(styles.secondary, Style::default().fg(LABEL_TEXT));
    }

    #[test]
    fn test_text_styles_uses_the_configured_secondary_color() {
        let config = AppConfig {
            secondary_text_color: Some("#a0a0a0".to_string()),
            ..Default::default()
        };
        let styles = text_styles(&config);
        assert_eq!(
            styles.secondary,
            Style::default().fg(Color::Rgb(0xA0, 0xA0, 0xA0))
        );
        assert_eq!(styles.normal, Style::default().fg(NORMAL_TEXT));
    }

    #[test]
    fn test_text_styles_falls_back_independently_for_invalid_values() {
        for raw in ["blue", "#2E3", "2E3440", ""] {
            let config = AppConfig {
                primary_text_color: Some(raw.to_string()),
                secondary_text_color: Some(raw.to_string()),
                ..Default::default()
            };
            let styles = text_styles(&config);
            assert_eq!(
                styles.normal,
                Style::default().fg(NORMAL_TEXT),
                "expected normal fallback for {raw:?}"
            );
            assert_eq!(
                styles.secondary,
                Style::default().fg(LABEL_TEXT),
                "expected secondary fallback for {raw:?}"
            );
        }
    }
}

use super::colors::{FOCUSED_BORDER, UNFOCUSED_BORDER};
use kanban_core::AppConfig;
use ratatui::style::Style;

/// Resolved accent styles for one frame, derived purely from [`AppConfig`].
///
/// `focused` styles the border of the currently focused box; `unfocused`
/// styles the border of an unfocused box. Box titles are not styled here:
/// ratatui renders borders before titles and an empty `Block::title_style`
/// patches nothing, so a title inherits its border's color automatically.
///
/// # Extensibility
///
/// This struct is the single role→style mapping every border call site
/// consumes. A future accent role (an insert-mode border, a title style
/// independent of the border, a per-panel accent) is one field added here
/// plus one branch in [`accent_styles`] — no call-site churn, because callers
/// read roles off this struct rather than reaching for the raw color
/// constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentStyles {
    pub focused: Style,
    pub unfocused: Style,
}

/// The built-in default accent styles, independent of any configuration.
/// Mirrors [`super::default_text_styles`]; built-in chrome pins to it so
/// configured colors never leak into it.
pub fn default_accent_styles() -> AccentStyles {
    accent_styles(&AppConfig::default())
}

/// Pure resolution of the configured accent colors against [`AppConfig`]:
/// unset, empty, or invalid values fall back to the built-in defaults
/// (`FOCUSED_BORDER` / `UNFOCUSED_BORDER`), exactly like
/// [`super::text_styles`] and [`super::highlight_background`].
pub fn accent_styles(config: &AppConfig) -> AccentStyles {
    AccentStyles {
        focused: Style::default().fg(config
            .focused_accent_color()
            .map(super::to_color)
            .unwrap_or(FOCUSED_BORDER)),
        unfocused: Style::default().fg(config
            .accent_color()
            .map(super::to_color)
            .unwrap_or(UNFOCUSED_BORDER)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::colors::{FOCUSED_BORDER, UNFOCUSED_BORDER};
    use ratatui::style::Color;

    #[test]
    fn test_default_accent_styles_ignores_configuration() {
        let configured = AppConfig {
            focused_accent_color: Some("#FF00FF".to_string()),
            ..Default::default()
        };
        assert_eq!(
            default_accent_styles(),
            accent_styles(&AppConfig::default())
        );
        assert_ne!(
            default_accent_styles().focused,
            accent_styles(&configured).focused
        );
        assert_eq!(
            default_accent_styles().focused,
            Style::default().fg(FOCUSED_BORDER)
        );
    }

    #[test]
    fn test_accent_styles_falls_back_to_built_in_defaults_when_unset() {
        let styles = accent_styles(&AppConfig::default());
        assert_eq!(styles.focused, Style::default().fg(FOCUSED_BORDER));
        assert_eq!(styles.unfocused, Style::default().fg(UNFOCUSED_BORDER));
    }

    #[test]
    fn test_accent_styles_uses_the_configured_focused_color() {
        let config = AppConfig {
            focused_accent_color: Some("#FF00FF".to_string()),
            ..Default::default()
        };
        let styles = accent_styles(&config);
        assert_eq!(
            styles.focused,
            Style::default().fg(Color::Rgb(0xFF, 0x00, 0xFF))
        );
        assert_eq!(styles.unfocused, Style::default().fg(UNFOCUSED_BORDER));
    }

    #[test]
    fn test_accent_styles_uses_the_configured_unfocused_color() {
        let config = AppConfig {
            accent_color: Some("#abcdef".to_string()),
            ..Default::default()
        };
        let styles = accent_styles(&config);
        assert_eq!(
            styles.unfocused,
            Style::default().fg(Color::Rgb(0xAB, 0xCD, 0xEF))
        );
        assert_eq!(styles.focused, Style::default().fg(FOCUSED_BORDER));
    }

    #[test]
    fn test_accent_styles_falls_back_independently_for_invalid_values() {
        for raw in ["cyan", "#2E3", "00FF00", ""] {
            let config = AppConfig {
                focused_accent_color: Some(raw.to_string()),
                accent_color: Some(raw.to_string()),
                ..Default::default()
            };
            let styles = accent_styles(&config);
            assert_eq!(
                styles.focused,
                Style::default().fg(FOCUSED_BORDER),
                "expected focused fallback for {raw:?}"
            );
            assert_eq!(
                styles.unfocused,
                Style::default().fg(UNFOCUSED_BORDER),
                "expected unfocused fallback for {raw:?}"
            );
        }
    }

    #[test]
    fn test_accent_color_config_key_sets_the_unfocused_accent() {
        let config: AppConfig = serde_json::from_str(r##"{"accent_color": "#FF0000"}"##).unwrap();
        let styles = accent_styles(&config);
        assert_eq!(
            styles.unfocused,
            Style::default().fg(Color::Rgb(0xFF, 0x00, 0x00)),
            "the `accent_color` config key should drive the unfocused accent"
        );
    }
}

use super::colors;
use super::token::ThemeToken;
use ratatui::style::{Color, Style};

/// A palette of token -> color. `dark()` reproduces the built-in constants
/// exactly; `light()` (added later) is an interchangeable palette behind the
/// same [`Theme::style`] interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    palette: Palette,
    overrides: ColorOverrides,
    /// Palette overrides supplied by a theme file and/or the inline `[colors]`
    /// block, keyed by token. Checked before the built-in palette; empty by
    /// default so the built-in palette is unchanged.
    palette_overrides: std::collections::BTreeMap<ThemeToken, Color>,
}

/// The five configurable color roles, parsed from [`kanban_core::AppConfig`].
/// Each maps onto exactly one [`ThemeToken`]; `None` means "use the palette".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColorOverrides {
    pub selected_bg: Option<Color>,
    pub normal_text: Option<Color>,
    pub secondary_text: Option<Color>,
    pub focused_border: Option<Color>,
    pub unfocused_border: Option<Color>,
}

impl ColorOverrides {
    /// Parse the five config keys; unset/empty/invalid already resolve to
    /// `None` via the `AppConfig` accessors, preserving per-key fallback.
    pub fn from_config(config: &kanban_core::AppConfig) -> Self {
        use super::highlight::to_color;
        Self {
            selected_bg: config.background_highlight_color().map(to_color),
            normal_text: config.primary_text_color().map(to_color),
            secondary_text: config.secondary_text_color().map(to_color),
            focused_border: config.focused_accent_color().map(to_color),
            unfocused_border: config.accent_color().map(to_color),
        }
    }
}

/// Which built-in palette a [`Theme`] resolves tokens against. `Light` is
/// added by the light-palette card; both implement the same [`Theme::style`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Palette {
    Dark,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            palette: Palette::Dark,
            overrides: ColorOverrides::default(),
            palette_overrides: std::collections::BTreeMap::new(),
        }
    }

    /// Attach config overrides so [`Theme::style`] resolves through them.
    pub fn with_overrides(mut self, overrides: ColorOverrides) -> Self {
        self.overrides = overrides;
        self
    }

    /// Attach palette overrides supplied by a theme file and/or the inline
    /// `[colors]` block. These take precedence over the built-in palette.
    pub fn with_palette_overrides(
        mut self,
        palette_overrides: std::collections::BTreeMap<ThemeToken, Color>,
    ) -> Self {
        self.palette_overrides = palette_overrides;
        self
    }

    /// Resolve a token to its palette color (ignores config overrides).
    pub fn color(&self, token: ThemeToken) -> Color {
        match self.palette {
            Palette::Dark => dark_color(token),
        }
    }

    /// Palette color with the config override for this token applied.
    pub fn resolve_color(&self, token: ThemeToken) -> Color {
        if let Some(color) = self.palette_overrides.get(&token) {
            return *color;
        }
        match token {
            ThemeToken::SelectedBg if self.overrides.selected_bg.is_some() => {
                self.overrides.selected_bg.unwrap()
            }
            ThemeToken::NormalText if self.overrides.normal_text.is_some() => {
                self.overrides.normal_text.unwrap()
            }
            ThemeToken::SecondaryText if self.overrides.secondary_text.is_some() => {
                self.overrides.secondary_text.unwrap()
            }
            ThemeToken::FocusedBorder if self.overrides.focused_border.is_some() => {
                self.overrides.focused_border.unwrap()
            }
            ThemeToken::UnfocusedBorder if self.overrides.unfocused_border.is_some() => {
                self.overrides.unfocused_border.unwrap()
            }
            _ => self.color(token),
        }
    }

    /// The single style resolution point: resolved color as foreground.
    pub fn style(&self, token: ThemeToken) -> Style {
        Style::default().fg(self.resolve_color(token))
    }
}

/// The built-in dark palette: every token maps to the constant it replaces.
fn dark_color(token: ThemeToken) -> Color {
    match token {
        ThemeToken::FocusedBorder => colors::FOCUSED_BORDER,
        ThemeToken::InsertBorder => colors::INSERT_BORDER,
        ThemeToken::UnfocusedBorder => colors::UNFOCUSED_BORDER,
        ThemeToken::DialogUnfocusedBorder => Color::DarkGray,
        ThemeToken::DeletedViewBorder => Color::Yellow,
        ThemeToken::SelectedBg => colors::SELECTED_BG,
        ThemeToken::ActiveItem => colors::ACTIVE_ITEM,
        ThemeToken::HighlightText => colors::HIGHLIGHT_TEXT,
        ThemeToken::NormalText => colors::NORMAL_TEXT,
        ThemeToken::SecondaryText => colors::LABEL_TEXT,
        ThemeToken::PlaceholderText => Color::Rgb(160, 160, 160),
        ThemeToken::FieldLabel => Color::Cyan,
        ThemeToken::PriorityCritical => colors::PRIORITY_CRITICAL,
        ThemeToken::PriorityHigh => colors::PRIORITY_HIGH,
        ThemeToken::PriorityMedium => colors::PRIORITY_MEDIUM,
        ThemeToken::PriorityLow => colors::PRIORITY_LOW,
        ThemeToken::Points1 => colors::POINTS_1,
        ThemeToken::Points2 => colors::POINTS_2,
        ThemeToken::Points3 => colors::POINTS_3,
        ThemeToken::Points4 => colors::POINTS_4,
        ThemeToken::Points5 => colors::POINTS_5,
        ThemeToken::StatusActive => colors::STATUS_ACTIVE,
        ThemeToken::StatusPlanning => colors::STATUS_PLANNING,
        ThemeToken::StatusCompleted => colors::STATUS_COMPLETED,
        ThemeToken::StatusCancelled => colors::STATUS_CANCELLED,
        ThemeToken::PopupBg => colors::POPUP_BG,
        ThemeToken::Error => colors::ERROR_COLOR,
        ThemeToken::Success => Color::Green,
        ThemeToken::Warning => Color::Yellow,
        ThemeToken::FlashDelete => colors::FLASH_DELETE,
        ThemeToken::FlashRestore => colors::FLASH_RESTORE,
        ThemeToken::SaveErrorBarFg => Color::White,
        ThemeToken::SaveErrorBarBg => Color::Red,
        ThemeToken::Muted => Color::Gray,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::colors::*;
    use crate::theme::token::ThemeToken;

    /// Every token must resolve to exactly the built-in constant it replaces,
    /// so the additive core is behavior-neutral.
    #[test]
    fn test_dark_palette_matches_built_in_constants() {
        let theme = Theme::dark();
        let cases: &[(ThemeToken, Color)] = &[
            (ThemeToken::FocusedBorder, FOCUSED_BORDER),
            (ThemeToken::InsertBorder, INSERT_BORDER),
            (ThemeToken::UnfocusedBorder, UNFOCUSED_BORDER),
            (ThemeToken::DialogUnfocusedBorder, Color::DarkGray),
            (ThemeToken::DeletedViewBorder, Color::Yellow),
            (ThemeToken::SelectedBg, SELECTED_BG),
            (ThemeToken::ActiveItem, ACTIVE_ITEM),
            (ThemeToken::HighlightText, HIGHLIGHT_TEXT),
            (ThemeToken::NormalText, NORMAL_TEXT),
            (ThemeToken::SecondaryText, LABEL_TEXT),
            (ThemeToken::PlaceholderText, Color::Rgb(160, 160, 160)),
            (ThemeToken::FieldLabel, Color::Cyan),
            (ThemeToken::PriorityCritical, PRIORITY_CRITICAL),
            (ThemeToken::PriorityHigh, PRIORITY_HIGH),
            (ThemeToken::PriorityMedium, PRIORITY_MEDIUM),
            (ThemeToken::PriorityLow, PRIORITY_LOW),
            (ThemeToken::Points1, POINTS_1),
            (ThemeToken::Points2, POINTS_2),
            (ThemeToken::Points3, POINTS_3),
            (ThemeToken::Points4, POINTS_4),
            (ThemeToken::Points5, POINTS_5),
            (ThemeToken::StatusActive, STATUS_ACTIVE),
            (ThemeToken::StatusPlanning, STATUS_PLANNING),
            (ThemeToken::StatusCompleted, STATUS_COMPLETED),
            (ThemeToken::StatusCancelled, STATUS_CANCELLED),
            (ThemeToken::PopupBg, POPUP_BG),
            (ThemeToken::Error, ERROR_COLOR),
            (ThemeToken::Success, Color::Green),
            (ThemeToken::Warning, Color::Yellow),
            (ThemeToken::FlashDelete, FLASH_DELETE),
            (ThemeToken::FlashRestore, FLASH_RESTORE),
            (ThemeToken::SaveErrorBarFg, Color::White),
            (ThemeToken::SaveErrorBarBg, Color::Red),
            (ThemeToken::Muted, Color::Gray),
        ];
        for (token, expected) in cases {
            assert_eq!(
                theme.color(*token),
                *expected,
                "token {token:?} must match its built-in color"
            );
        }
    }

    #[test]
    fn test_palette_overrides_win_for_listed_tokens_and_leave_the_rest_alone() {
        let mut overrides = std::collections::BTreeMap::new();
        overrides.insert(ThemeToken::NormalText, Color::Rgb(10, 20, 30));
        let theme = Theme::dark().with_palette_overrides(overrides);

        // Overridden token resolves to the supplied color.
        assert_eq!(
            theme.resolve_color(ThemeToken::NormalText),
            Color::Rgb(10, 20, 30)
        );
        // A token with no override still resolves to the built-in palette.
        assert_eq!(theme.resolve_color(ThemeToken::Success), Color::Green);
        // The raw palette color is untouched by overrides.
        assert_eq!(theme.color(ThemeToken::NormalText), colors::NORMAL_TEXT);
    }

    #[test]
    fn test_palette_overrides_take_precedence_over_config_color_overrides() {
        let mut overrides = std::collections::BTreeMap::new();
        overrides.insert(ThemeToken::NormalText, Color::Rgb(1, 2, 3));
        let config_overrides = ColorOverrides {
            normal_text: Some(Color::Rgb(200, 200, 200)),
            ..Default::default()
        };
        let theme = Theme::dark()
            .with_overrides(config_overrides)
            .with_palette_overrides(overrides);
        // The theme-file / inline [colors] layer wins over the legacy key.
        assert_eq!(
            theme.resolve_color(ThemeToken::NormalText),
            Color::Rgb(1, 2, 3)
        );
    }
}

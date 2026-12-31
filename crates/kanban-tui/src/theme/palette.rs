use super::colors;
use super::mode::ThemeMode;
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

/// Which built-in palette a [`Theme`] resolves tokens against. Both variants
/// implement the same [`Theme::style`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Palette {
    Dark,
    Light,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            palette: Palette::Dark,
            overrides: ColorOverrides::default(),
            palette_overrides: std::collections::BTreeMap::new(),
        }
    }

    /// The light-terminal palette: dark ink and `Dark*` accents for light
    /// backgrounds. Interchangeable with [`Theme::dark`] behind the same
    /// [`Theme::style`].
    pub fn light() -> Self {
        Self {
            palette: Palette::Light,
            overrides: ColorOverrides::default(),
            palette_overrides: std::collections::BTreeMap::new(),
        }
    }

    /// Build the palette for a resolved [`ThemeMode`].
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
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
            Palette::Light => light_color(token),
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

/// The built-in light palette. Contrast rationale by token group:
///
/// - **Text roles** invert luminance: the dark palette's light ink becomes
///   dark ink (`NormalText` White→Black), so text stays legible on a light
///   terminal background.
/// - **Accents** (borders, priority, points, status, feedback) keep their
///   hue but drop to a dark tone (`#800000`, `#008000`, `#808000`, `#008080`,
///   `#800080` — the classic ANSI dark-palette values) so they stay legible
///   on a light background. Explicit RGB is used rather than ANSI `Dark*`
///   variants both because ratatui only exposes `DarkGray` and because RGB
///   is terminal-palette independent.
/// - **Selection and popup backgrounds** become light fills (light blue,
///   light gray) rather than saturated ones, so the dark ink of selected rows
///   and popup text stays legible on top of them.
/// - **Self-contained pairs** (save-error bar fg/bg, delete/restore flashes)
///   are saturated fg-on-bg combinations that read correctly against any
///   terminal background, so they are unchanged.
fn light_color(token: ThemeToken) -> Color {
    match token {
        ThemeToken::FocusedBorder => Color::Rgb(0, 128, 128),
        ThemeToken::InsertBorder => Color::Rgb(128, 0, 0),
        ThemeToken::UnfocusedBorder => Color::DarkGray,
        ThemeToken::DialogUnfocusedBorder => Color::Gray,
        ThemeToken::DeletedViewBorder => Color::Rgb(128, 128, 0),
        ThemeToken::SelectedBg => Color::Rgb(173, 216, 230),
        ThemeToken::ActiveItem => Color::Rgb(0, 128, 0),
        ThemeToken::HighlightText => Color::Rgb(128, 128, 0),
        ThemeToken::NormalText => Color::Black,
        ThemeToken::SecondaryText => colors::LABEL_TEXT,
        ThemeToken::PlaceholderText => Color::Rgb(140, 140, 140),
        ThemeToken::FieldLabel => Color::Rgb(0, 128, 128),
        ThemeToken::PriorityCritical => Color::Rgb(128, 0, 0),
        ThemeToken::PriorityHigh => Color::Rgb(178, 34, 34),
        ThemeToken::PriorityMedium => Color::Rgb(128, 128, 0),
        ThemeToken::PriorityLow => Color::Black,
        ThemeToken::Points1 => Color::Rgb(0, 128, 128),
        ThemeToken::Points2 => Color::Rgb(0, 128, 0),
        ThemeToken::Points3 => Color::Rgb(128, 128, 0),
        ThemeToken::Points4 => Color::Rgb(128, 0, 128),
        ThemeToken::Points5 => Color::Rgb(128, 0, 0),
        ThemeToken::StatusActive => Color::Rgb(0, 128, 0),
        ThemeToken::StatusPlanning => Color::Rgb(128, 128, 0),
        ThemeToken::StatusCompleted => Color::Gray,
        ThemeToken::StatusCancelled => Color::Rgb(128, 0, 0),
        ThemeToken::PopupBg => Color::Rgb(235, 235, 235),
        ThemeToken::Error => Color::Rgb(128, 0, 0),
        ThemeToken::Success => Color::Rgb(0, 128, 0),
        ThemeToken::Warning => Color::Rgb(128, 128, 0),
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
    use crate::theme::mode::ThemeMode;
    use crate::theme::providers::ConfigProvider;
    use crate::theme::surface::ThemeSurface;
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

    /// Every token resolves to a light-background-appropriate value: dark
    /// ink for text, `Dark*` accent variants, light fills for selection and
    /// popup backgrounds. The exhaustive match in `light_color` makes the
    /// coverage compiler-enforced; this table pins the values.
    #[test]
    fn test_light_palette_resolves_every_token_to_its_light_value() {
        let theme = Theme::light();
        let cases: &[(ThemeToken, Color)] = &[
            (ThemeToken::FocusedBorder, Color::Rgb(0, 128, 128)),
            (ThemeToken::InsertBorder, Color::Rgb(128, 0, 0)),
            (ThemeToken::UnfocusedBorder, Color::DarkGray),
            (ThemeToken::DialogUnfocusedBorder, Color::Gray),
            (ThemeToken::DeletedViewBorder, Color::Rgb(128, 128, 0)),
            (ThemeToken::SelectedBg, Color::Rgb(173, 216, 230)),
            (ThemeToken::ActiveItem, Color::Rgb(0, 128, 0)),
            (ThemeToken::HighlightText, Color::Rgb(128, 128, 0)),
            (ThemeToken::NormalText, Color::Black),
            (ThemeToken::SecondaryText, Color::DarkGray),
            (ThemeToken::PlaceholderText, Color::Rgb(140, 140, 140)),
            (ThemeToken::FieldLabel, Color::Rgb(0, 128, 128)),
            (ThemeToken::PriorityCritical, Color::Rgb(128, 0, 0)),
            (ThemeToken::PriorityHigh, Color::Rgb(178, 34, 34)),
            (ThemeToken::PriorityMedium, Color::Rgb(128, 128, 0)),
            (ThemeToken::PriorityLow, Color::Black),
            (ThemeToken::Points1, Color::Rgb(0, 128, 128)),
            (ThemeToken::Points2, Color::Rgb(0, 128, 0)),
            (ThemeToken::Points3, Color::Rgb(128, 128, 0)),
            (ThemeToken::Points4, Color::Rgb(128, 0, 128)),
            (ThemeToken::Points5, Color::Rgb(128, 0, 0)),
            (ThemeToken::StatusActive, Color::Rgb(0, 128, 0)),
            (ThemeToken::StatusPlanning, Color::Rgb(128, 128, 0)),
            (ThemeToken::StatusCompleted, Color::Gray),
            (ThemeToken::StatusCancelled, Color::Rgb(128, 0, 0)),
            (ThemeToken::PopupBg, Color::Rgb(235, 235, 235)),
            (ThemeToken::Error, Color::Rgb(128, 0, 0)),
            (ThemeToken::Success, Color::Rgb(0, 128, 0)),
            (ThemeToken::Warning, Color::Rgb(128, 128, 0)),
            (ThemeToken::FlashDelete, FLASH_DELETE),
            (ThemeToken::FlashRestore, FLASH_RESTORE),
            (ThemeToken::SaveErrorBarFg, Color::White),
            (ThemeToken::SaveErrorBarBg, Color::Red),
            (ThemeToken::Muted, Color::Gray),
        ];
        assert_eq!(cases.len(), ThemeToken::all().len());
        for (token, expected) in cases {
            assert_eq!(
                theme.color(*token),
                *expected,
                "token {token:?} must resolve to its light value"
            );
        }
    }

    /// Contrast rationale spot-checks: text roles invert luminance (dark ink
    /// on a light terminal) while accents keep their hue at `Dark*` strength.
    #[test]
    fn test_light_palette_inverts_text_roles_and_darkens_accents() {
        let light = Theme::light();
        let dark = Theme::dark();
        // Text roles: light ink becomes dark ink.
        assert_eq!(light.color(ThemeToken::NormalText), Color::Black);
        assert_eq!(dark.color(ThemeToken::NormalText), Color::White);
        // Accents: same hue family, darker tone for contrast on light.
        assert_eq!(
            light.color(ThemeToken::FocusedBorder),
            Color::Rgb(0, 128, 128)
        );
        assert_eq!(dark.color(ThemeToken::FocusedBorder), Color::Cyan);
        assert_eq!(
            light.color(ThemeToken::PriorityCritical),
            Color::Rgb(128, 0, 0)
        );
        // Selection background is a light fill, not a saturated one, so the
        // dark ink of selected rows stays legible.
        assert_eq!(
            light.color(ThemeToken::SelectedBg),
            Color::Rgb(173, 216, 230)
        );
        assert_eq!(dark.color(ThemeToken::SelectedBg), Color::Blue);
    }

    /// End-to-end: `theme = system` defers to the terminal; a light terminal
    /// renders the light palette, a dark terminal keeps the dark one, and an
    /// explicit `theme = light` config pins light over a dark terminal.
    #[test]
    fn test_system_config_with_light_terminal_resolves_light_palette_end_to_end() {
        let config = ConfigProvider::new(&kanban_core::AppConfig {
            theme: Some("system".into()),
            ..Default::default()
        });
        let terminal = FakeTerminal(ThemeMode::Light);
        let surface = ThemeSurface::resolve(&[&config, &terminal]);
        let theme = Theme::for_mode(surface.mode());
        assert_eq!(surface.mode(), ThemeMode::Light);
        assert_eq!(theme.color(ThemeToken::NormalText), Color::Black);
        assert_eq!(
            theme.color(ThemeToken::FocusedBorder),
            Color::Rgb(0, 128, 128)
        );
    }

    #[test]
    fn test_system_config_with_dark_terminal_keeps_dark_palette_end_to_end() {
        let config = ConfigProvider::new(&kanban_core::AppConfig {
            theme: Some("system".into()),
            ..Default::default()
        });
        let terminal = FakeTerminal(ThemeMode::Dark);
        let surface = ThemeSurface::resolve(&[&config, &terminal]);
        let theme = Theme::for_mode(surface.mode());
        assert_eq!(surface.mode(), ThemeMode::Dark);
        assert_eq!(theme.color(ThemeToken::NormalText), Color::White);
    }

    #[test]
    fn test_explicit_light_config_pins_light_over_dark_terminal() {
        let config = ConfigProvider::new(&kanban_core::AppConfig {
            theme: Some("light".into()),
            ..Default::default()
        });
        let terminal = FakeTerminal(ThemeMode::Dark);
        let surface = ThemeSurface::resolve(&[&config, &terminal]);
        let theme = Theme::for_mode(surface.mode());
        assert_eq!(surface.mode(), ThemeMode::Light);
        assert_eq!(theme.color(ThemeToken::NormalText), Color::Black);
    }

    struct FakeTerminal(ThemeMode);

    impl crate::theme::ThemeProvider for FakeTerminal {
        fn name(&self) -> &'static str {
            "fake-terminal"
        }
        fn detect(&self) -> Option<ThemeMode> {
            Some(self.0)
        }
        fn priority(&self) -> u8 {
            50
        }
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

use super::colors;
use super::token::ThemeToken;
use ratatui::style::{Color, Style};

/// A palette of token -> color. `dark()` reproduces the built-in constants
/// exactly; `light()` (added later) is an interchangeable palette behind the
/// same [`Theme::style`] interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    palette: Palette,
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
        }
    }

    /// Resolve a token to its palette color. Single resolution point.
    pub fn color(&self, token: ThemeToken) -> Color {
        match self.palette {
            Palette::Dark => dark_color(token),
        }
    }

    /// The single style resolution point: palette color as foreground.
    pub fn style(&self, token: ThemeToken) -> Style {
        Style::default().fg(self.color(token))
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
}

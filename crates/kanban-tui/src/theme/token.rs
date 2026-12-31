/// One semantic color role in the theme system.
///
/// Every render site names a [`ThemeToken`]; no render site names a raw
/// [`ratatui::style::Color`]. A [`super::theme::Theme`] maps each token to a
/// concrete color for the active palette (dark or light), and the five
/// configurable config keys override exactly the tokens they name. This is the
/// single set of "keys to tie values to" across every colorable area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ThemeToken {
    // --- borders / structure ---
    /// Border and title of the currently focused box (config: focused_accent_color).
    FocusedBorder,
    /// Border of the insert-mode indicator.
    InsertBorder,
    /// Border and title of an unfocused box (config: accent_color).
    UnfocusedBorder,
    /// The darker border dialogs draw around an unfocused input field.
    DialogUnfocusedBorder,
    /// Border of the deleted-archived-items view when focused.
    DeletedViewBorder,

    // --- selection / items ---
    /// Background of the selected/highlighted row (config: background_highlight).
    SelectedBg,
    /// The green used for the active/current item and checked markers.
    ActiveItem,
    /// Foreground of highlighted/search-match text.
    HighlightText,

    // --- text roles ---
    /// Primary text (config: primary_text_color).
    NormalText,
    /// De-emphasized text: labels, suffixes, hints (config: secondary_text_color).
    SecondaryText,
    /// Muted placeholder text in an empty input field.
    PlaceholderText,

    // --- field labels (emphasis, cyan) ---
    /// Cyan emphasis label (field names, section headers, counts).
    FieldLabel,

    // --- priority ---
    PriorityCritical,
    PriorityHigh,
    PriorityMedium,
    PriorityLow,

    // --- points ---
    Points1,
    Points2,
    Points3,
    Points4,
    Points5,

    // --- sprint status ---
    StatusActive,
    StatusPlanning,
    StatusCompleted,
    StatusCancelled,

    // --- feedback / chrome ---
    /// Background painted behind modal popups.
    PopupBg,
    /// Error red (save errors, ended markers, error log).
    Error,
    /// Success green.
    Success,
    /// Warning yellow.
    Warning,
    /// Background flash when a card is being deleted/archived.
    FlashDelete,
    /// Background flash when a card is being restored.
    FlashRestore,
    /// Foreground of the save-error bar.
    SaveErrorBarFg,
    /// Background of the save-error bar.
    SaveErrorBarBg,
    /// De-emphasized-but-not-secondary chrome (gray).
    Muted,
}

impl ThemeToken {
    /// The canonical snake_case config key for this token (e.g. `normal_text`).
    /// This is the key users write in `[colors]` and theme files.
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeToken::FocusedBorder => "focused_border",
            ThemeToken::InsertBorder => "insert_border",
            ThemeToken::UnfocusedBorder => "unfocused_border",
            ThemeToken::DialogUnfocusedBorder => "dialog_unfocused_border",
            ThemeToken::DeletedViewBorder => "deleted_view_border",
            ThemeToken::SelectedBg => "selected_bg",
            ThemeToken::ActiveItem => "active_item",
            ThemeToken::HighlightText => "highlight_text",
            ThemeToken::NormalText => "normal_text",
            ThemeToken::SecondaryText => "secondary_text",
            ThemeToken::PlaceholderText => "placeholder_text",
            ThemeToken::FieldLabel => "field_label",
            ThemeToken::PriorityCritical => "priority_critical",
            ThemeToken::PriorityHigh => "priority_high",
            ThemeToken::PriorityMedium => "priority_medium",
            ThemeToken::PriorityLow => "priority_low",
            ThemeToken::Points1 => "points_1",
            ThemeToken::Points2 => "points_2",
            ThemeToken::Points3 => "points_3",
            ThemeToken::Points4 => "points_4",
            ThemeToken::Points5 => "points_5",
            ThemeToken::StatusActive => "status_active",
            ThemeToken::StatusPlanning => "status_planning",
            ThemeToken::StatusCompleted => "status_completed",
            ThemeToken::StatusCancelled => "status_cancelled",
            ThemeToken::PopupBg => "popup_bg",
            ThemeToken::Error => "error",
            ThemeToken::Success => "success",
            ThemeToken::Warning => "warning",
            ThemeToken::FlashDelete => "flash_delete",
            ThemeToken::FlashRestore => "flash_restore",
            ThemeToken::SaveErrorBarFg => "save_error_bar_fg",
            ThemeToken::SaveErrorBarBg => "save_error_bar_bg",
            ThemeToken::Muted => "muted",
        }
    }

    /// Parse a config key into a token. Case-insensitive with surrounding
    /// whitespace trimmed; `None` for unknown keys.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "focused_border" => Some(ThemeToken::FocusedBorder),
            "insert_border" => Some(ThemeToken::InsertBorder),
            "unfocused_border" => Some(ThemeToken::UnfocusedBorder),
            "dialog_unfocused_border" => Some(ThemeToken::DialogUnfocusedBorder),
            "deleted_view_border" => Some(ThemeToken::DeletedViewBorder),
            "selected_bg" => Some(ThemeToken::SelectedBg),
            "active_item" => Some(ThemeToken::ActiveItem),
            "highlight_text" => Some(ThemeToken::HighlightText),
            "normal_text" => Some(ThemeToken::NormalText),
            "secondary_text" => Some(ThemeToken::SecondaryText),
            "placeholder_text" => Some(ThemeToken::PlaceholderText),
            "field_label" => Some(ThemeToken::FieldLabel),
            "priority_critical" => Some(ThemeToken::PriorityCritical),
            "priority_high" => Some(ThemeToken::PriorityHigh),
            "priority_medium" => Some(ThemeToken::PriorityMedium),
            "priority_low" => Some(ThemeToken::PriorityLow),
            "points_1" => Some(ThemeToken::Points1),
            "points_2" => Some(ThemeToken::Points2),
            "points_3" => Some(ThemeToken::Points3),
            "points_4" => Some(ThemeToken::Points4),
            "points_5" => Some(ThemeToken::Points5),
            "status_active" => Some(ThemeToken::StatusActive),
            "status_planning" => Some(ThemeToken::StatusPlanning),
            "status_completed" => Some(ThemeToken::StatusCompleted),
            "status_cancelled" => Some(ThemeToken::StatusCancelled),
            "popup_bg" => Some(ThemeToken::PopupBg),
            "error" => Some(ThemeToken::Error),
            "success" => Some(ThemeToken::Success),
            "warning" => Some(ThemeToken::Warning),
            "flash_delete" => Some(ThemeToken::FlashDelete),
            "flash_restore" => Some(ThemeToken::FlashRestore),
            "save_error_bar_fg" => Some(ThemeToken::SaveErrorBarFg),
            "save_error_bar_bg" => Some(ThemeToken::SaveErrorBarBg),
            "muted" => Some(ThemeToken::Muted),
            _ => None,
        }
    }

    /// Every token, for iterating when validating or round-tripping.
    pub fn all() -> &'static [ThemeToken] {
        use ThemeToken::*;
        &[
            FocusedBorder,
            InsertBorder,
            UnfocusedBorder,
            DialogUnfocusedBorder,
            DeletedViewBorder,
            SelectedBg,
            ActiveItem,
            HighlightText,
            NormalText,
            SecondaryText,
            PlaceholderText,
            FieldLabel,
            PriorityCritical,
            PriorityHigh,
            PriorityMedium,
            PriorityLow,
            Points1,
            Points2,
            Points3,
            Points4,
            Points5,
            StatusActive,
            StatusPlanning,
            StatusCompleted,
            StatusCancelled,
            PopupBg,
            Error,
            Success,
            Warning,
            FlashDelete,
            FlashRestore,
            SaveErrorBarFg,
            SaveErrorBarBg,
            Muted,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_as_str_round_trips_through_parse_for_every_token() {
        for token in ThemeToken::all() {
            assert_eq!(
                ThemeToken::parse(token.as_str()),
                Some(*token),
                "token {:?} must round-trip through as_str/parse",
                token
            );
        }
    }

    #[test]
    fn test_parse_is_case_insensitive_and_trims_whitespace() {
        assert_eq!(
            ThemeToken::parse("  NORMAL_TEXT "),
            Some(ThemeToken::NormalText)
        );
        assert_eq!(
            ThemeToken::parse("Focused_Border"),
            Some(ThemeToken::FocusedBorder)
        );
    }

    #[test]
    fn test_parse_returns_none_for_unknown_keys() {
        assert_eq!(ThemeToken::parse("chartreuse"), None);
        assert_eq!(ThemeToken::parse(""), None);
        assert_eq!(ThemeToken::parse("not_a_token"), None);
    }

    #[test]
    fn test_all_covers_every_variant_exactly_once() {
        let all = ThemeToken::all();
        let mut names: Vec<&str> = all.iter().map(|t| t.as_str()).collect();
        names.sort_unstable();
        let mut deduped = names.clone();
        deduped.dedup();
        assert_eq!(names.len(), deduped.len(), "as_str names must be unique");
        assert_eq!(all.len(), 34, "all() must list every token");
    }
}

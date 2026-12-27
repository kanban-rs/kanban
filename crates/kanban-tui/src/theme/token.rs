/// One semantic color role in the theme system.
///
/// Every render site names a [`ThemeToken`]; no render site names a raw
/// [`ratatui::style::Color`]. A [`super::theme::Theme`] maps each token to a
/// concrete color for the active palette (dark or light), and the five
/// configurable config keys override exactly the tokens they name. This is the
/// single set of "keys to tie values to" across every colorable area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

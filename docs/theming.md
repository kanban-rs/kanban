# Theming design — centralized color management (KAN-1866)

Design doc for the SOLID theming refactor. This document is the gate for the
implementation tree (KAN-1869 → KAN-1874, KAN-1867, KAN-1868, KAN-1864); every
decision the children inherit is recorded here in a DECIDED section. Read this
before touching `crates/kanban-tui/src/theme/`.

## Current state (inventory basis)

- `crates/kanban-tui/src/theme/colors.rs` defines 26 anonymous `Color`
  constants (borders, item colors, text colors, priority, points, status,
  popup, flash).
- Three ad-hoc per-frame config resolvers exist:
  `theme::text_styles(&AppConfig)` (`TextStyles { normal, secondary }`),
  `theme::accent_styles(&AppConfig)` (`AccentStyles { focused, unfocused }`),
  `theme::highlight_background(&AppConfig)` (`Color`). They are re-resolved on
  every frame via `App::text_styles()/accent_styles()/highlight_bg()`.
- 102 raw `Color::` literal sites exist outside `src/theme/` (verified with
  `grep -rn "Color::" crates/kanban-tui/src --include="*.rs" | grep -v "src/theme/" | wc -l`
  on `origin/develop` @ de385469). All 102 are in production code; none are in
  test-only code inside `src/`.
- Only 5 colors are configurable, as flat `#RRGGBB` keys in `AppConfig`
  (`kanban-core`): `background_highlight`, `primary_text_color`,
  `secondary_text_color`, `focused_accent_color`, `unfocused_accent_color`.
  Their built-in defaults are the canonical hex constants in
  `kanban-service/src/config.rs` (`DEFAULT_HIGHLIGHT_HEX` = `#0000FF`,
  `DEFAULT_PRIMARY_TEXT_HEX` = `#FFFFFF`, `DEFAULT_SECONDARY_TEXT_HEX` =
  `#808080`, `DEFAULT_FOCUSED_ACCENT_HEX` = `#00FFFF`,
  `DEFAULT_UNFOCUSED_ACCENT_HEX` = `#FFFFFF`).

## Theme API sketch

Two new modules in `crates/kanban-tui/src/theme/` (KAN-1869, additive):

```rust
/// One semantic color role. Every render site names a token; no render site
/// names a Color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeToken {
    // borders / structure
    FocusedBorder,
    InsertBorder,
    UnfocusedBorder,
    DialogUnfocusedBorder,   // the hardcoded Color::DarkGray unfocused border in dialogs
    DeletedViewBorder,       // deleted_view_focused_border()
    // selection / items
    SelectedBg,
    ActiveItem,
    HighlightText,
    // text roles
    NormalText,
    SecondaryText,
    LabelText,
    PlaceholderText,         // text_field.rs Color::Rgb(160,160,160)
    // priority / points / status (built-in palettes)
    PriorityCritical, PriorityHigh, PriorityMedium, PriorityLow,
    Points1, Points2, Points3, Points4, Points5,
    StatusActive, StatusPlanning, StatusCompleted, StatusCancelled,
    // feedback / chrome
    PopupBg,
    Error,
    Success,
    Warning,
    FlashDelete,
    FlashRestore,
    SaveErrorBarFg, SaveErrorBarBg,
}

/// A palette: every token -> one Color, plus the display-hex view of the five
/// configurable roles used by the settings editor / README text.
pub struct Theme {
    colors: [(ThemeToken, Color); N],
}

impl Theme {
    pub fn dark() -> Self { /* today's constants + DEFAULT_*_HEX values */ }
    pub fn light() -> Self { /* KAN-1868 */ }
    pub fn color(&self, token: ThemeToken) -> Color { /* palette lookup */ }
    /// Single resolution point: palette value with optional config override.
    pub fn style(&self, token: ThemeToken, overrides: &ColorOverrides) -> Style;
}

/// The 5 configurable roles, parsed once from AppConfig per frame.
pub struct ColorOverrides {
    pub selected_bg: Option<Color>,       // background_highlight
    pub normal_text: Option<Color>,       // primary_text_color
    pub secondary_text: Option<Color>,    // secondary_text_color
    pub focused_border: Option<Color>,    // focused_accent_color
    pub unfocused_border: Option<Color>,  // unfocused_accent_color
}
```

Resolution order (the config-override layering): **palette value → config
override for the token → rendered style**. A config override replaces the
palette color for exactly one token and nothing else, preserving today's
per-key fallback semantics (unset/empty/invalid → built-in default, already
handled by the `AppConfig` accessors returning `Option<HexColor>`).

### SOLID mapping

- **S** — one resolver (`Theme::style`) owns color resolution; renderers own
  layout only.
- **O** — adding a role = adding a token variant + palette values; no
  call-site churn (open extension, closed modification).
- **L** — `Theme::dark()` and `Theme::light()` are interchangeable palettes
  behind the same `style(token)` interface.
- **I** — renderers request single tokens, never color bags or raw Colors.
- **D** — UI depends on `ThemeToken` + `Theme` abstractions; `AppConfig`
  maps its keys onto tokens through `ColorOverrides`, never the reverse.

## ThemeToken inventory

Every one of the 102 raw sites and the 26 constants maps to a token. Site
counts are from `origin/develop`; each phase migrates its listed files.

### `theme/colors.rs` constants (26) → tokens (KAN-1869)

| Constant | Value | Token |
|---|---|---|
| FOCUSED_BORDER | Cyan | FocusedBorder |
| INSERT_BORDER | Red | InsertBorder |
| UNFOCUSED_BORDER | White | UnfocusedBorder |
| SELECTED_BG | Blue | SelectedBg |
| ACTIVE_ITEM | Green | ActiveItem |
| DONE_TEXT | DarkGray | SecondaryText (alias; DONE_TEXT is unused by any site today — keep the token, drop the constant in KAN-1874 if dead) |
| NORMAL_TEXT | White | NormalText |
| LABEL_TEXT | DarkGray | SecondaryText (LabelText folds into SecondaryText: both are DarkGray and both are the "de-emphasized" role; the config key `secondary_text_color` overrides them together, exactly as `text_styles()` does today) |
| HIGHLIGHT_TEXT | Yellow | HighlightText |
| PRIORITY_CRITICAL/HIGH/MEDIUM/LOW | Red/LightRed/Yellow/White | PriorityCritical/High/Medium/Low |
| POINTS_1..5 | Cyan/Green/Yellow/LightMagenta/Red | Points1..Points5 |
| STATUS_ACTIVE/PLANNING/COMPLETED/CANCELLED | Green/Yellow/Gray/Red | StatusActive/Planning/Completed/Cancelled |
| POPUP_BG | Black | PopupBg |
| ERROR_COLOR | Red | Error |
| FLASH_DELETE | Red | FlashDelete |
| FLASH_RESTORE | Blue | FlashRestore |

### Hardcoded literals outside `theme/` (102 sites)

Grouped by the phase that migrates them (file-disjoint phases; counts verified
against `origin/develop`):

**KAN-1871 — dialogs (26 sites)** `ui/dialogs/boards.rs` (12),
`ui/dialogs/cards.rs` (8), `ui/dialogs/columns.rs` (4), `ui/dialogs/mod.rs` (2):

- `Color::Black` popup backgrounds (cards.rs:40,202; columns.rs:20; mod.rs:33)
  → `PopupBg` (4 sites; the relationship-style popups that also use Black live
  in components/ and are KAN-1872's)
- `Color::Yellow` labels/cursor/caret (boards.rs:54,91,99,106; cards.rs:66,93,118,218;
  columns.rs:39,63; mod.rs:42) → `HighlightText`
- `Color::White` list values (boards.rs:57,90,102,109) → `NormalText`
- `Color::Cyan` field labels (boards.rs:89,123) → new token `FieldLabel`?
  No — these are emphasis labels; map to `HighlightText`? No: they are Cyan,
  a distinct role. Map to a new token **`FieldLabel`** (Cyan), shared with
  error_log headers, sprint_detail counts, card_detail_sections sprint names,
  conflict_popup options, help_popup context name.
- `Color::DarkGray` hints/unfocused borders (boards.rs:68,131; cards.rs:63,224;
  columns.rs:36) → `SecondaryText` for hints; `DialogUnfocusedBorder` for the
  two border sites (cards.rs:63, columns.rs:36)

(12 + 8 + 4 + 2 = 26 sites.)

**KAN-1872 — components (42 sites)** `relationship_popup.rs` (12),
`sprint_assign_list.rs` (10), `conflict_popup.rs` (8), `selection_dialog.rs`
(7), `help_popup.rs` (3), `footer.rs` (2):

- `Color::Black` popup bg (relationship_popup:26, conflict_popup:18,73,
  selection_dialog:275,366) → `PopupBg`
- `Color::Yellow` (relationship_popup:48,60; sprint_assign_list:25;
  conflict_popup:36,91; selection_dialog:287,382; help_popup:100; footer:33)
  → `HighlightText`
- `Color::White` (relationship_popup:59,70,108,112; sprint_assign_list:33,39,48,54,71;
  selection_dialog:305,307; footer:64) → `NormalText`
- `Color::Green` (sprint_assign_list:36,51,66; relationship_popup:110) →
  `StatusActive` (semantically "current/checked", same green as ACTIVE_ITEM —
  map to `ActiveItem` instead; both are Green. DECIDED: `ActiveItem`)
- `Color::Red` (sprint_assign_list:68) → `Error` (ended-sprint marker reads as
  destructive/terminal; `Error` is the shared red)
- `Color::Gray` (relationship_popup:50) → `SecondaryText`? No — Gray ≠
  DarkGray. Inactive search border. Map to **`InactiveSearchBorder`**? Overkill
  for one site: map to `UnfocusedBorder` would change color (White). DECIDED:
  new token **`Muted`** (Gray), reserved for de-emphasized-but-not-secondary
  chrome; `DONE_TEXT`-class grays that are actually DarkGray fold into
  SecondaryText.
- `Color::DarkGray` (relationship_popup:65,125,140; selection_dialog:388;
  help_popup:120) → `SecondaryText`
- `Color::Cyan` (conflict_popup:42,51,95,101; help_popup:60) → `FieldLabel`

(12 + 10 + 8 + 7 + 3 + 2 = 42 sites.)

**KAN-1873 — views + stragglers (34 sites)** `error_log.rs` (9),
`settings_view.rs` (6), `sprint_detail.rs` (4), `app/defaults.rs` (4),
`ui/mod.rs` (2), plus `banner.rs` (2), `card_detail_sections.rs` (2),
`radio_list.rs` (1), `text_field.rs` (1), `render_strategy.rs` (1),
`scroll_indicators.rs` (1), `board_detail.rs` (1):

- error_log: Cyan headers/separator → `FieldLabel`; Yellow warn →
  `HighlightText`; Red `[ERROR]` → `Error`; DarkGray borders/footer →
  `SecondaryText`
- settings_view: Yellow selected checkbox → `HighlightText`; White text →
  `NormalText`; DarkGray values → `SecondaryText`
- sprint_detail: Red ended marker → `Error`; Cyan counts → `FieldLabel`;
  DarkGray border → `SecondaryText`
- app/defaults.rs: these 4 sites are inside `#[cfg(test)]` assertions
  (`Color::White`, `Color::DarkGray`, `Rgb(0xD8,0xDE,0xE9)`, `Rgb(0xA0,0xA0,0xA0)`
  in `mod tests`) — they move to the sanctioned exceptions list (test-only),
  not to tokens
- ui/mod.rs save-error bar: White on Red → `SaveErrorBarFg`/`SaveErrorBarBg`
- banner.rs: Red/Green → `Error`/`Success`
- card_detail_sections.rs: Red due-date → `Error`; Cyan sprint name →
  `FieldLabel`
- radio_list.rs Yellow selected header → `HighlightText`
- text_field.rs `Rgb(160,160,160)` placeholder → `PlaceholderText`
- render_strategy.rs Cyan column header → `FieldLabel`
- scroll_indicators.rs DarkGray → `SecondaryText`
- board_detail.rs Cyan active sprint prefix → `FieldLabel`

(9 + 6 + 4 + 2 + 2 + 2 + 1 + 1 + 1 + 1 + 1 = 30 production sites; the
remaining 4 `Color::` hits in `app/defaults.rs` are test-only.)

New tokens introduced by the migration (beyond colors.rs): `DialogUnfocusedBorder`
(DarkGray, dialog-only unfocused input border — distinct from `UnfocusedBorder`
(White) because dialogs hardcode a darker border than the panel accent),
`FieldLabel` (Cyan), `Muted` (Gray), `PlaceholderText` (mid-gray Rgb),
`Error`/`Success`/`Warning` (feedback), `SaveErrorBarFg`/`SaveErrorBarBg`.

Re-verify the inventory at each migration with:

```sh
grep -rn "Color::" crates/kanban-tui/src --include="*.rs" | grep -v "src/theme/"
```

## DECIDED: config-key scheme

**Flat per-key (status quo), extended — no `[theme]` section, no theme files.**

The five existing keys stay exactly as they are (flat, `Option<String>` hex in
`AppConfig`). New color roles gained by this refactor are **not** given config
keys (see the scope decision below). The only new key the refactor adds is
`theme` (auto|dark|light — KAN-1867), which is also flat, following the
KAN-1863 convention of grouped flat color keys.

Rationale: a `[theme]` section would break the flat `AppConfig`/`AppConfigDto`
shape, the settings editor buffer, `strip_defaults`, and the reset facility —
all of which enumerate flat keys — for zero user benefit at 6 keys. Theme
*files* are out of scope entirely; palettes are built-in.

## DECIDED: dark/light detection mechanism (input for KAN-1867)

**Detection input: the `COLORFGBG` environment variable**, with a
`theme = dark|light` config key as the explicit override and `auto` (default)
following detection.

Mechanism:

1. `AppConfig::theme: Option<String>` accepts `auto` (default when unset),
   `dark`, `light`. Any other value → `auto` + one startup warning in the
   error log, mirroring the existing `invalid_color_values` pattern.
2. At startup (and on config change), `Theme` selection runs:
   - explicit `dark`/`light` → that palette;
   - `auto` → parse `COLORFGBG` (`<fg>;<bg>`, e.g. `15;0`; the semicolon
     separates the two indices, and the background index is the second field).
     If present and parseable, compute the background's luminance from the
     standard xterm-16 palette and pick `light` when luminance ≥ 128, else
     `dark`.
   - `auto` with `COLORFGBG` absent/unparseable → `dark` (the current
     behavior; dark stays the safe default — a false "light" on a dark
     terminal is worse than never detecting light).
3. `COLORFGBG` is set by many terminal emulators (including most Linux ones);
   where absent, the app is dark unless the user sets `theme = light`. This
   is a deliberate floor: no OSC-query probing (it would require terminal
   response parsing and would fight the TUI's raw mode).

This is the mechanism KAN-1867 must implement; do not decide it solo.

## DECIDED: enforcement grep exceptions

The KAN-1873 guard runs (conceptually):

```sh
grep -rn "Color::" crates/kanban-tui/src --include="*.rs" \
  | grep -v "crates/kanban-tui/src/theme/" \
  | <strip #[cfg(test)] blocks and test files>   # must be empty
```

Sanctioned exceptions (the only places raw `Color::` may survive):

1. `crates/kanban-tui/src/theme/**` — the palette home. All palettes and the
   `to_color` hex conversion live here.
2. `#[cfg(test)]` blocks inside `src/` — test assertions legitimately pin
   expected colors (e.g. `app/defaults.rs` tests, `theme/{text,accent}.rs`
   resolver tests). The existing `*_source_guard.rs` tests already use the
   `strip_test_modules` helper from `kanban_domain::capabilities` for this;
   the guard reuses it.
3. `crates/kanban-tui/tests/**` — integration tests assert rendered colors;
   they are outside the `src/` grep root anyway.

No other exceptions. `Color::Reset`/`Color::Indexed` do not currently appear
anywhere in `src/`, so they need no entry — if one ever appears, it goes
through a token.

Enforcement form: an integration test (`theme_enforcement_guard.rs` in
`crates/kanban-tui/tests/`) following the `accent_source_guard.rs` pattern —
it walks `src/`, strips test modules, and fails on any `Color::` outside
`theme/`. CI already runs `cargo test --all-features`, so the guard lands with
no CI change; a separate CI grep step is unnecessary duplication.

## DECIDED: new-config-key scope

**Deferred.** The refactor makes every color themeable *in code* (token +
palette), but only the 5 existing keys stay configurable. New config keys for
priority/points/status/popup colors are **not** created by this tree. No new
card is required (the card said: create one only if they ship; they don't).

Rationale: each key multiplies the settings-editor, validation, reset, and
README surface; the 102 sites collapse to ~30 distinct tokens, and the
high-value configurable roles (text, accents, highlight) already exist. If a
user later needs priority colors configurable, it is one token + one key +
one editor row — a small follow-up card against the finalized Theme.

## Migration order (each boundary green)

| Phase | Card | Files | Change |
|---|---|---|---|
| 1 | KAN-1869 | `theme/token.rs`, `theme/theme.rs` (new); `theme/colors.rs` re-exports kept | Additive: ThemeToken enum + Theme with dark palette; palette-equality test pins every token to the old constant; zero call-site changes |
| 2 | KAN-1870 | `theme/{text,accent,highlight}.rs`, `app/defaults.rs` | Resolvers route through `Theme::style` + `ColorOverrides`; behavior-identical; existing accent/text/highlight tests pass unmodified |
| 3a | KAN-1871 | `ui/dialogs/{boards,cards,columns,mod}.rs` | 26 sites → tokens (dialogs only) |
| 3b | KAN-1872 | `components/{relationship_popup,sprint_assign_list,conflict_popup,selection_dialog,help_popup,footer}.rs` | 42 sites → tokens (file-disjoint from 3a; either order, separate PRs) |
| 4 | KAN-1873 | `ui/{error_log,settings_view,sprint_detail,mod}.rs`, `app/defaults.rs`, `components/{banner,card_detail_sections,radio_list,text_field}.rs`, `render_strategy.rs`, `scroll_indicators.rs`, `ui/board_detail.rs` + `tests/theme_enforcement_guard.rs` | Remaining 30 production sites (the 4 `Color::` hits in defaults.rs are test-only → exceptions list) → tokens; guard lands |
| 5 | KAN-1867 | `kanban-core/src/config.rs`, `kanban-service/src/config.rs` (Dto), `theme/` | `theme` key + COLORFGBG detection per the DECIDED section; selection only, dark stays default |
| 6 | KAN-1868 | `theme/` | `Theme::light()` palette + contrast rationale + end-to-end light test |
| 7 | KAN-1874 | `theme/colors.rs`, docs | Retire dead constants/re-exports; document the system (`docs/theming.md` grows into the reference or a `theme/README.md`); README cross-link |
| 8 | KAN-1864 | `kanban-service/src/config.rs` (`DEFAULT_*_HEX`), `theme/` palette | Tune default values once, against the finalized Theme palette; reset round-trip test; README |

Every phase compiles and passes `cargo test --all-features` on its own
boundary. Phases 3a/3b are the only parallelizable pair.

## SOLID mapping (recorded)

- **S**: one resolver (`Theme::style`) owns color resolution; renderers own
  layout only.
- **O**: new token + palette default; no call-site churn.
- **L**: dark/light palettes interchangeable behind `style(token)`.
- **I**: renderers request single tokens.
- **D**: UI depends on tokens; config maps keys to tokens via overrides.

## Child scoping

Each child card above is scoped to one agent session with an explicit file
list; this doc is the shared contract. Root verification = this doc merged +
children queued.
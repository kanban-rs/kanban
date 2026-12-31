use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ratatui::style::Color;
use serde::Deserialize;

use crate::theme::token::ThemeToken;

/// A parsed theme file: an optional `extends` parent theme file and a nested
/// `colors` map of group -> token name -> `#RRGGBB` (e.g. `[colors.text]
/// normal`). Deserializes from both TOML and JSON.
#[derive(Debug, Default, Deserialize)]
pub struct ThemeFile {
    #[serde(default)]
    pub extends: Option<String>,
    #[serde(default)]
    pub colors: BTreeMap<String, BTreeMap<String, String>>,
}

/// Errors while loading the theme-file chain.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ThemeFileError {
    #[error("theme file '{0}' not found")]
    NotFound(String),
    #[error("theme file '{0}' failed to parse: {1}")]
    Parse(String, String),
    #[error("circular theme-file extends chain involving '{0}'")]
    Circular(String),
}

/// Load a theme file and merge in its parents via `extends`. The deepest
/// ancestor's colors are applied first, then each descendant overrides them
/// (per group, per token). `extends` paths are resolved relative to the
/// referencing file. A circular extends chain is a [`ThemeFileError::Circular`].
pub fn load_merged_colors(path: &Path) -> Result<NestedColors, ThemeFileError> {
    let mut chain: Vec<PathBuf> = Vec::new();
    load_merged_colors_inner(path, &mut chain)
}

/// A nested palette: group -> token name -> `#RRGGBB`.
pub type NestedColors = BTreeMap<String, BTreeMap<String, String>>;

fn load_merged_colors_inner(
    path: &Path,
    chain: &mut Vec<PathBuf>,
) -> Result<NestedColors, ThemeFileError> {
    let canonical = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if chain.contains(&canonical) {
        return Err(ThemeFileError::Circular(canonical.display().to_string()));
    }
    chain.push(canonical.clone());

    let content = std::fs::read_to_string(path)
        .map_err(|_| ThemeFileError::NotFound(path.display().to_string()))?;
    let theme_file: ThemeFile = parse_theme_file(path, &content)?;

    // Start from the parent's colors (if any), then let this file override.
    let mut merged = match &theme_file.extends {
        Some(extends) => {
            let parent = resolve_extends(path, extends);
            load_merged_colors_inner(&parent, chain)?
        }
        None => NestedColors::new(),
    };
    merge_nested(&mut merged, &theme_file.colors);
    chain.pop();
    Ok(merged)
}

/// Overlay `overlay` onto `base` group-by-group, token-by-token; `overlay` wins.
fn merge_nested(base: &mut NestedColors, overlay: &NestedColors) {
    for (group, tokens) in overlay {
        let group_map = base.entry(group.clone()).or_default();
        for (token, hex) in tokens {
            group_map.insert(token.clone(), hex.clone());
        }
    }
}

fn parse_theme_file(path: &Path, content: &str) -> Result<ThemeFile, ThemeFileError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let parsed: Result<ThemeFile, String> = match ext {
        "json" => serde_json::from_str(content).map_err(|e| e.to_string()),
        _ => toml::from_str(content).map_err(|e| e.to_string()),
    };
    parsed.map_err(|e| ThemeFileError::Parse(path.display().to_string(), e))
}

/// Resolve an `extends` target relative to the referencing file's directory.
fn resolve_extends(referencing_file: &Path, extends: &str) -> PathBuf {
    let target = Path::new(extends);
    if target.is_absolute() {
        target.to_path_buf()
    } else {
        referencing_file
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(target)
    }
}

/// The theme file path for a config: the explicit `theme_file` value (with
/// `~` expanded), or the auto-discovered `theme.toml`/`theme.json` next to the
/// config file. `None` when neither exists.
pub fn theme_file_path(config: &kanban_core::AppConfig) -> Option<PathBuf> {
    if let Some(explicit) = config.theme_file.as_deref() {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(expand_tilde(trimmed)));
        }
    }
    let location = kanban_service::config::effective_configuration_location(config);
    let config_dir = Path::new(&location).parent()?;
    for name in ["theme.toml", "theme.json"] {
        let candidate = config_dir.join(name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// Expand a leading `~` to the user's home directory.
fn expand_tilde(path: &str) -> String {
    if path == "~" {
        return home_dir().unwrap_or_else(|| path.to_string());
    }
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return format!("{home}/{rest}");
        }
    }
    path.to_string()
}

fn home_dir() -> Option<String> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()
        .filter(|h| !h.is_empty())
}

/// Map a nested `[colors.<group>] <token>` pair to a [`ThemeToken`]. Group and
/// token names are case-insensitive and whitespace-trimmed. `None` for unknown
/// pairs. This is the single group -> token lookup for the nested palette.
pub fn token_from_nested(group: &str, name: &str) -> Option<ThemeToken> {
    use ThemeToken::*;
    let group = group.trim().to_ascii_lowercase();
    let name = name.trim().to_ascii_lowercase();
    match (group.as_str(), name.as_str()) {
        ("text", "normal") => Some(NormalText),
        ("text", "secondary") => Some(SecondaryText),
        ("text", "placeholder") => Some(PlaceholderText),
        ("text", "label") => Some(FieldLabel),
        ("text", "highlight") => Some(HighlightText),
        ("text", "muted") => Some(Muted),
        ("borders", "focused") => Some(FocusedBorder),
        ("borders", "unfocused") => Some(UnfocusedBorder),
        ("borders", "insert") => Some(InsertBorder),
        ("borders", "dialog_unfocused") => Some(DialogUnfocusedBorder),
        ("borders", "deleted_view") => Some(DeletedViewBorder),
        ("selection", "selected_bg") => Some(SelectedBg),
        ("selection", "active") => Some(ActiveItem),
        ("priority", "critical") => Some(PriorityCritical),
        ("priority", "high") => Some(PriorityHigh),
        ("priority", "medium") => Some(PriorityMedium),
        ("priority", "low") => Some(PriorityLow),
        ("points", "1") => Some(Points1),
        ("points", "2") => Some(Points2),
        ("points", "3") => Some(Points3),
        ("points", "4") => Some(Points4),
        ("points", "5") => Some(Points5),
        ("status", "active") => Some(StatusActive),
        ("status", "planning") => Some(StatusPlanning),
        ("status", "completed") => Some(StatusCompleted),
        ("status", "cancelled") => Some(StatusCancelled),
        ("feedback", "error") => Some(Error),
        ("feedback", "success") => Some(Success),
        ("feedback", "warning") => Some(Warning),
        ("feedback", "flash_delete") => Some(FlashDelete),
        ("feedback", "flash_restore") => Some(FlashRestore),
        ("chrome", "popup_bg") => Some(PopupBg),
        ("chrome", "save_error_bar_fg") => Some(SaveErrorBarFg),
        ("chrome", "save_error_bar_bg") => Some(SaveErrorBarBg),
        _ => None,
    }
}

/// Resolve the merged palette overrides from a config: the theme file (if any,
/// following `extends`) merged with the inline `[colors]`, the inline values
/// winning. Nested `[colors.<group>] <token>` pairs are mapped to tokens via
/// [`token_from_nested`]; unknown pairs and invalid hex are skipped with a
/// warning.
pub fn resolve_palette_overrides(
    config: &kanban_core::AppConfig,
) -> Result<BTreeMap<ThemeToken, Color>, ThemeFileError> {
    let mut merged: NestedColors = NestedColors::new();
    if let Some(path) = theme_file_path(config) {
        if path.exists() {
            merged = load_merged_colors(&path)?;
        }
    }
    if let Some(colors) = &config.colors {
        merge_nested(&mut merged, colors);
    }

    let mut overrides = BTreeMap::new();
    for (group, tokens) in merged {
        for (token_name, hex) in tokens {
            match token_from_nested(&group, &token_name) {
                None => {
                    tracing::warn!("Ignoring unknown theme color '{group}.{token_name}'");
                }
                Some(token) => match hex.trim().parse::<kanban_core::HexColor>() {
                    Ok(color) => {
                        overrides.insert(token, Color::Rgb(color.r, color.g, color.b));
                    }
                    Err(e) => {
                        tracing::warn!("Ignoring theme color '{group}.{token_name}': {e}");
                    }
                },
            }
        }
    }
    Ok(overrides)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn write_theme(dir: &TempDir, name: &str, content: &str) -> PathBuf {
        let path = dir.path().join(name);
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        path
    }

    const THEME_TOML: &str = r##"
[colors.text]
normal = "#FFFFFF"
[colors.borders]
focused = "#00FFFF"
"##;

    #[test]
    fn test_load_merged_colors_reads_a_single_nested_toml_theme_file() {
        let dir = TempDir::new().unwrap();
        let path = write_theme(&dir, "theme.toml", THEME_TOML);
        let merged = load_merged_colors(&path).unwrap();
        assert_eq!(
            merged
                .get("text")
                .and_then(|g| g.get("normal"))
                .map(String::as_str),
            Some("#FFFFFF")
        );
        assert_eq!(
            merged
                .get("borders")
                .and_then(|g| g.get("focused"))
                .map(String::as_str),
            Some("#00FFFF")
        );
    }

    #[test]
    fn test_load_merged_colors_reads_a_nested_json_theme_file() {
        let dir = TempDir::new().unwrap();
        let path = write_theme(
            &dir,
            "theme.json",
            r##"{"colors": {"text": {"normal": "#ABCDEF"}}}"##,
        );
        let merged = load_merged_colors(&path).unwrap();
        assert_eq!(
            merged
                .get("text")
                .and_then(|g| g.get("normal"))
                .map(String::as_str),
            Some("#ABCDEF")
        );
    }

    #[test]
    fn test_load_merged_colors_child_overrides_parent_per_token() {
        let dir = TempDir::new().unwrap();
        write_theme(
            &dir,
            "parent.toml",
            r##"
[colors.text]
normal = "#111111"
secondary = "#222222"
"##,
        );
        let child = dir.path().join("child.toml");
        std::fs::write(
            &child,
            r##"
extends = "parent.toml"
[colors.text]
normal = "#FFFFFF"
"##,
        )
        .unwrap();
        let merged = load_merged_colors(&child).unwrap();
        // Child overrides text.normal, inherits text.secondary.
        assert_eq!(
            merged
                .get("text")
                .and_then(|g| g.get("normal"))
                .map(String::as_str),
            Some("#FFFFFF")
        );
        assert_eq!(
            merged
                .get("text")
                .and_then(|g| g.get("secondary"))
                .map(String::as_str),
            Some("#222222")
        );
    }

    #[test]
    fn test_load_merged_colors_detects_a_circular_extends_chain() {
        let dir = TempDir::new().unwrap();
        let a = dir.path().join("a.toml");
        let b = dir.path().join("b.toml");
        std::fs::write(&a, r##"extends = "b.toml""##).unwrap();
        std::fs::write(&b, r##"extends = "a.toml""##).unwrap();
        let err = load_merged_colors(&a).unwrap_err();
        assert!(matches!(err, ThemeFileError::Circular(_)), "got {err:?}");
    }

    #[test]
    fn test_load_merged_colors_reports_a_missing_file() {
        let dir = TempDir::new().unwrap();
        let missing = dir.path().join("nope.toml");
        let err = load_merged_colors(&missing).unwrap_err();
        assert!(matches!(err, ThemeFileError::NotFound(_)), "got {err:?}");
    }

    #[test]
    fn test_token_from_nested_maps_groups_and_tokens() {
        assert_eq!(
            token_from_nested("text", "normal"),
            Some(ThemeToken::NormalText)
        );
        assert_eq!(
            token_from_nested("borders", "focused"),
            Some(ThemeToken::FocusedBorder)
        );
        assert_eq!(
            token_from_nested("status", "active"),
            Some(ThemeToken::StatusActive)
        );
        // Case-insensitive and trimmed.
        assert_eq!(
            token_from_nested(" TEXT ", " Normal "),
            Some(ThemeToken::NormalText)
        );
        // Unknown pairs defer.
        assert_eq!(token_from_nested("text", "chartreuse"), None);
        assert_eq!(token_from_nested("nope", "normal"), None);
    }

    #[test]
    fn test_resolve_palette_overrides_maps_inline_nested_colors() {
        let mut text = BTreeMap::new();
        text.insert("normal".to_string(), "#FFFFFF".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        let config = kanban_core::AppConfig {
            colors: Some(colors),
            ..Default::default()
        };
        let overrides = resolve_palette_overrides(&config).unwrap();
        assert_eq!(
            overrides.get(&ThemeToken::NormalText),
            Some(&Color::Rgb(255, 255, 255))
        );
    }

    #[test]
    fn test_resolve_palette_overrides_inline_wins_over_theme_file() {
        let dir = TempDir::new().unwrap();
        let theme = write_theme(&dir, "theme.toml", THEME_TOML);
        let mut text = BTreeMap::new();
        text.insert("normal".to_string(), "#FFFFFF".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        let config = kanban_core::AppConfig {
            theme_file: Some(theme.display().to_string()),
            colors: Some(colors),
            ..Default::default()
        };
        let overrides = resolve_palette_overrides(&config).unwrap();
        assert_eq!(
            overrides.get(&ThemeToken::NormalText),
            Some(&Color::Rgb(255, 255, 255))
        );
    }

    #[test]
    fn test_resolve_palette_overrides_autodiscovers_theme_file_beside_config() {
        let dir = TempDir::new().unwrap();
        write_theme(&dir, "theme.toml", THEME_TOML);
        let config = kanban_core::AppConfig {
            configuration_location: Some(dir.path().join("config.toml").display().to_string()),
            ..Default::default()
        };
        let overrides = resolve_palette_overrides(&config).unwrap();
        assert_eq!(
            overrides.get(&ThemeToken::NormalText),
            Some(&Color::Rgb(255, 255, 255))
        );
    }

    #[test]
    fn test_resolve_palette_overrides_skips_unknown_pairs_and_bad_hex() {
        let mut text = BTreeMap::new();
        text.insert("chartreuse".to_string(), "#FFFFFF".to_string());
        text.insert("normal".to_string(), "not-a-color".to_string());
        let mut borders = BTreeMap::new();
        borders.insert("focused".to_string(), "#00FF00".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        colors.insert("borders".to_string(), borders);
        let config = kanban_core::AppConfig {
            colors: Some(colors),
            ..Default::default()
        };
        let overrides = resolve_palette_overrides(&config).unwrap();
        assert_eq!(overrides.len(), 1);
        assert_eq!(
            overrides.get(&ThemeToken::FocusedBorder),
            Some(&Color::Rgb(0, 255, 0))
        );
    }

    #[test]
    fn test_expand_tilde_replaces_leading_tilde_with_home() {
        let home = home_dir();
        if let Some(home) = home {
            assert_eq!(expand_tilde("~/x.toml"), format!("{home}/x.toml"));
        }
        assert_eq!(expand_tilde("/abs/x.toml"), "/abs/x.toml");
        assert_eq!(expand_tilde("relative.toml"), "relative.toml");
    }
}

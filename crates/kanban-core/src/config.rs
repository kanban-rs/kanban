use crate::CoreResult;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_STORAGE_BACKEND: &str = "json";
pub const DEFAULT_JSON_FILENAME: &str = "boards.json";
pub const DEFAULT_SQLITE_FILENAME: &str = "boards.sqlite";
pub const DEFAULT_SERVER_ADDR: &str = "127.0.0.1:0";

pub fn validate_prefix_format(prefix: &str) -> bool {
    if prefix.is_empty() {
        return false;
    }
    if prefix.starts_with('-') || prefix.ends_with('-') {
        return false;
    }
    prefix
        .chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// The user's explicit theme preference from the `theme` config key.
/// `System` (the default) defers to the platform/terminal providers; `Dark`
/// and `Light` pin the palette regardless of detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    Light,
}

impl ThemePreference {
    /// Parses a raw config value. Accepts `dark`, `light`, `system`
    /// case-insensitively with surrounding whitespace trimmed; anything else
    /// is `None` (treated as unset and reported as invalid).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "system" => Some(Self::System),
            _ => None,
        }
    }

    /// Canonical lowercase string for this preference, matching the values
    /// [`ThemePreference::parse`] accepts.
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemePreference::System => "system",
            ThemePreference::Dark => "dark",
            ThemePreference::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_location: Option<String>,
    #[serde(
        default,
        alias = "default_branch_prefix",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_card_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_sprint_prefix: Option<String>,
    #[serde(
        default,
        alias = "default_format",
        skip_serializing_if = "Option::is_none"
    )]
    pub editing_format: Option<String>,
    #[serde(
        default,
        alias = "default_db_mode",
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_backend: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_sort_field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_sort_order: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_addr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_highlight: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_text_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary_text_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focused_accent_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Optional path to a dedicated theme file (TOML or JSON) supplying palette
    /// colors. Auto-discovered next to the config file when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_file: Option<String>,
    /// Inline palette overrides as a nested map: group -> token name ->
    /// `#RRGGBB` (e.g. `[colors.text] normal`). Merged over the theme file,
    /// which is merged over the built-in palette.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<BTreeMap<String, BTreeMap<String, String>>>,
}

impl AppConfig {
    pub fn effective_default_card_prefix(&self) -> &str {
        self.default_card_prefix.as_deref().unwrap_or("task")
    }

    pub fn effective_default_sprint_prefix(&self) -> &str {
        self.default_sprint_prefix.as_deref().unwrap_or("sprint")
    }

    pub fn effective_storage_backend(&self) -> &str {
        self.storage_backend
            .as_deref()
            .unwrap_or(DEFAULT_STORAGE_BACKEND)
    }

    pub fn effective_editing_format(&self) -> &str {
        self.editing_format.as_deref().unwrap_or("json")
    }

    pub fn effective_configuration_format(&self) -> &str {
        self.configuration_format.as_deref().unwrap_or("toml")
    }

    pub fn effective_storage_location(&self) -> String {
        self.storage_location.clone().unwrap_or_else(|| {
            match self.effective_storage_backend() {
                "sqlite" => DEFAULT_SQLITE_FILENAME,
                _ => DEFAULT_JSON_FILENAME,
            }
            .to_string()
        })
    }

    pub fn effective_server_addr(&self) -> &str {
        self.server_addr.as_deref().unwrap_or(DEFAULT_SERVER_ADDR)
    }

    /// `None` when unset or when the stored string is not `#RRGGBB`; an invalid
    /// string never fails deserialization of the rest of the file.
    pub fn background_highlight_color(&self) -> Option<crate::HexColor> {
        self.background_highlight
            .as_deref()
            .and_then(|raw| raw.parse().ok())
    }

    /// Every color key whose stored value is neither empty ("built-in
    /// default") nor a valid `#RRGGBB`, as `(key, error)` pairs. Startup logs
    /// one warning per entry; the values then resolve to their defaults via
    /// the individual accessors.
    pub fn invalid_color_values(&self) -> Vec<(&'static str, String)> {
        let color_keys: [(&'static str, Option<&str>); 5] = [
            ("background_highlight", self.background_highlight.as_deref()),
            ("primary_text_color", self.primary_text_color.as_deref()),
            ("secondary_text_color", self.secondary_text_color.as_deref()),
            ("focused_accent_color", self.focused_accent_color.as_deref()),
            ("accent_color", self.accent_color.as_deref()),
        ];
        color_keys
            .into_iter()
            .filter_map(|(key, raw)| {
                let raw = raw?;
                if raw.is_empty() {
                    return None;
                }
                raw.parse::<crate::HexColor>()
                    .err()
                    .map(|e| (key, format!("{e}; using the built-in default")))
            })
            .collect()
    }

    /// Resets every color key — background highlight, primary and secondary
    /// text colors, focused and general accent colors — to `None`, which the
    /// TUI resolves to the built-in default. This is the single source of
    /// truth for the color-key set (the same set [`invalid_color_values`
    /// reports]); the service-layer `reset_all_colors` and the TUI reset
    /// action both build on it. Non-color keys are left untouched.
    pub fn clear_all_colors(&mut self) {
        self.background_highlight = None;
        self.primary_text_color = None;
        self.secondary_text_color = None;
        self.focused_accent_color = None;
        self.accent_color = None;
    }

    /// The parsed `theme` preference. Unset or invalid values resolve to
    /// [`ThemePreference::System`] so detection still runs; invalid values are
    /// additionally reported by [`invalid_theme_value`](Self::invalid_theme_value).
    pub fn theme_preference(&self) -> ThemePreference {
        self.theme
            .as_deref()
            .and_then(ThemePreference::parse)
            .unwrap_or_default()
    }

    /// The raw `theme` value when it is present, non-empty, and not a valid
    /// `dark`/`light`/`system`, for the startup warning. `None` when unset,
    /// empty, or valid.
    pub fn invalid_theme_value(&self) -> Option<&str> {
        self.theme
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty() && ThemePreference::parse(raw).is_none())
    }

    /// Every inline `colors` entry whose value is neither empty ("built-in
    /// default") nor a valid `#RRGGBB`, as `(group.token, error)` pairs.
    /// Startup logs one warning per entry; the values then resolve to the
    /// built-in default.
    pub fn invalid_color_overrides(&self) -> Vec<(String, String)> {
        self.colors
            .iter()
            .flatten()
            .flat_map(|(group, tokens)| {
                tokens.iter().filter_map(move |(token, raw)| {
                    if raw.is_empty() {
                        return None;
                    }
                    raw.parse::<crate::HexColor>().err().map(|e| {
                        (
                            format!("{group}.{token}"),
                            format!("{e}; using the built-in default"),
                        )
                    })
                })
            })
            .collect()
    }

    /// `None` when unset or when the stored string is not `#RRGGBB`; an invalid
    /// string never fails deserialization of the rest of the file.
    pub fn primary_text_color(&self) -> Option<crate::HexColor> {
        self.primary_text_color
            .as_deref()
            .and_then(|raw| raw.parse().ok())
    }

    /// `None` when unset or when the stored string is not `#RRGGBB`; an invalid
    /// string never fails deserialization of the rest of the file.
    pub fn secondary_text_color(&self) -> Option<crate::HexColor> {
        self.secondary_text_color
            .as_deref()
            .and_then(|raw| raw.parse().ok())
    }

    /// `None` when unset or when the stored string is not `#RRGGBB`; an invalid
    /// string never fails deserialization of the rest of the file.
    pub fn focused_accent_color(&self) -> Option<crate::HexColor> {
        self.focused_accent_color
            .as_deref()
            .and_then(|raw| raw.parse().ok())
    }

    /// `None` when unset or when the stored string is not `#RRGGBB`; an invalid
    /// string never fails deserialization of the rest of the file.
    pub fn accent_color(&self) -> Option<crate::HexColor> {
        self.accent_color
            .as_deref()
            .and_then(|raw| raw.parse().ok())
    }

    pub fn validate_values(&self) -> CoreResult<()> {
        if let Some(ref v) = self.storage_backend {
            if !matches!(v.as_str(), "json" | "sqlite") {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid storage_backend '{}': must be 'json' or 'sqlite'",
                    v
                )));
            }
        }
        if let Some(ref v) = self.editing_format {
            if !matches!(v.as_str(), "json" | "toml") {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid editing_format '{}': must be 'json' or 'toml'",
                    v
                )));
            }
        }
        if let Some(ref v) = self.configuration_format {
            if !matches!(v.as_str(), "json" | "toml") {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid configuration_format '{}': must be 'json' or 'toml'",
                    v
                )));
            }
        }
        if let Some(ref v) = self.default_card_prefix {
            if !validate_prefix_format(v) {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid default_card_prefix '{}': must be non-empty, alphanumeric with hyphens/underscores, no leading/trailing hyphens",
                    v
                )));
            }
        }
        if let Some(ref v) = self.default_sprint_prefix {
            if !validate_prefix_format(v) {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid default_sprint_prefix '{}': must be non-empty, alphanumeric with hyphens/underscores, no leading/trailing hyphens",
                    v
                )));
            }
        }
        if let Some(ref v) = self.server_addr {
            if v.parse::<std::net::SocketAddr>().is_err() {
                return Err(crate::CoreError::Validation(format!(
                    "Invalid server_addr '{}': must be host:port (e.g. 0.0.0.0:5175)",
                    v
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_appconfig_omits_board_sort_when_none() {
        let config = AppConfig::default();
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(!serialized.contains("board_sort_field"));
        assert!(!serialized.contains("board_sort_order"));
    }

    #[test]
    fn test_appconfig_serializes_board_sort_when_set() {
        let config = AppConfig {
            board_sort_field: Some("Name".into()),
            board_sort_order: Some("Descending".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("board_sort_field"));
        assert!(serialized.contains("Name"));
        assert!(serialized.contains("board_sort_order"));
        assert!(serialized.contains("Descending"));
    }

    #[test]
    fn test_effective_storage_backend() {
        let config = AppConfig::default();
        assert_eq!(config.effective_storage_backend(), "json");

        let config = AppConfig {
            storage_backend: Some("sqlite".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_storage_backend(), "sqlite");
    }

    #[test]
    fn test_effective_editing_format() {
        let config = AppConfig::default();
        assert_eq!(config.effective_editing_format(), "json");

        let config = AppConfig {
            editing_format: Some("toml".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_editing_format(), "toml");
    }

    #[test]
    fn test_effective_default_card_prefix() {
        let config = AppConfig::default();
        assert_eq!(config.effective_default_card_prefix(), "task");

        let config = AppConfig {
            default_card_prefix: Some("feat".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_default_card_prefix(), "feat");
    }

    #[test]
    fn test_effective_default_sprint_prefix() {
        let config = AppConfig::default();
        assert_eq!(config.effective_default_sprint_prefix(), "sprint");

        let config = AppConfig {
            default_sprint_prefix: Some("iteration".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_default_sprint_prefix(), "iteration");
    }

    #[test]
    fn test_effective_configuration_format() {
        let config = AppConfig::default();
        assert_eq!(config.effective_configuration_format(), "toml");

        let config = AppConfig {
            configuration_format: Some("json".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_configuration_format(), "json");
    }

    #[test]
    fn test_effective_storage_location_defaults_to_json() {
        let config = AppConfig::default();
        assert_eq!(config.effective_storage_location(), "boards.json");
    }

    #[test]
    fn test_effective_storage_location_sqlite_when_backend_sqlite() {
        let config = AppConfig {
            storage_backend: Some("sqlite".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_storage_location(), "boards.sqlite");
    }

    #[test]
    fn test_effective_storage_location_custom_relative() {
        let config = AppConfig {
            storage_location: Some("my_data.json".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_storage_location(), "my_data.json");
    }

    #[test]
    fn test_effective_storage_location_custom_absolute() {
        let config = AppConfig {
            storage_location: Some("/tmp/my_data.json".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_storage_location(), "/tmp/my_data.json");
    }

    #[test]
    fn test_validate_prefix_format_valid() {
        assert!(validate_prefix_format("task"));
        assert!(validate_prefix_format("feat"));
        assert!(validate_prefix_format("FEAT-123"));
        assert!(validate_prefix_format("my_prefix"));
        assert!(validate_prefix_format("a"));
    }

    #[test]
    fn test_validate_prefix_format_invalid() {
        assert!(!validate_prefix_format(""));
        assert!(!validate_prefix_format("-feat"));
        assert!(!validate_prefix_format("feat-"));
        assert!(!validate_prefix_format("feat/bad"));
        assert!(!validate_prefix_format("feat bad"));
        assert!(!validate_prefix_format("feat@123"));
    }

    #[test]
    fn test_validate_values_default_config_passes() {
        let config = AppConfig::default();
        config.validate_values().unwrap();
    }

    #[test]
    fn test_validate_values_valid_storage_backend_passes() {
        for backend in &["json", "sqlite"] {
            let config = AppConfig {
                storage_backend: Some(backend.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_invalid_storage_backend_fails() {
        let config = AppConfig {
            storage_backend: Some("yaml".into()),
            ..Default::default()
        };
        let err = config.validate_values().unwrap_err();
        assert!(err.to_string().contains("storage_backend"));
        assert!(err.to_string().contains("yaml"));
    }

    #[test]
    fn test_validate_values_valid_editing_format_passes() {
        for fmt in &["json", "toml"] {
            let config = AppConfig {
                editing_format: Some(fmt.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_valid_toml_editing_format_passes() {
        let config = AppConfig {
            editing_format: Some("toml".into()),
            ..Default::default()
        };
        config.validate_values().unwrap();
    }

    #[test]
    fn test_validate_values_invalid_editing_format_fails() {
        let config = AppConfig {
            editing_format: Some("yaml".into()),
            ..Default::default()
        };
        let err = config.validate_values().unwrap_err();
        assert!(err.to_string().contains("editing_format"));
    }

    #[test]
    fn test_validate_values_valid_configuration_format_passes() {
        for fmt in &["json", "toml"] {
            let config = AppConfig {
                configuration_format: Some(fmt.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_invalid_configuration_format_fails() {
        let config = AppConfig {
            configuration_format: Some("yaml".into()),
            ..Default::default()
        };
        let err = config.validate_values().unwrap_err();
        assert!(err.to_string().contains("configuration_format"));
        assert!(err.to_string().contains("yaml"));
    }

    #[test]
    fn test_validate_values_valid_card_prefix_passes() {
        for prefix in &["task", "feat", "FEAT-123", "my_prefix"] {
            let config = AppConfig {
                default_card_prefix: Some(prefix.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_invalid_card_prefix_fails() {
        for prefix in &["", "-feat", "feat-", "feat/bad", "feat bad"] {
            let config = AppConfig {
                default_card_prefix: Some(prefix.to_string()),
                ..Default::default()
            };
            let err = config.validate_values().unwrap_err();
            assert!(err.to_string().contains("default_card_prefix"));
        }
    }

    #[test]
    fn test_validate_values_valid_sprint_prefix_passes() {
        for prefix in &["sprint", "SP", "iteration-1"] {
            let config = AppConfig {
                default_sprint_prefix: Some(prefix.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_invalid_sprint_prefix_fails() {
        for prefix in &["", "sprint/1", "-sprint"] {
            let config = AppConfig {
                default_sprint_prefix: Some(prefix.to_string()),
                ..Default::default()
            };
            let err = config.validate_values().unwrap_err();
            assert!(err.to_string().contains("default_sprint_prefix"));
        }
    }

    #[test]
    fn test_effective_server_addr_defaults_to_loopback_ephemeral() {
        let config = AppConfig::default();
        assert_eq!(config.effective_server_addr(), "127.0.0.1:0");
    }

    #[test]
    fn test_effective_server_addr_returns_configured_value() {
        let config = AppConfig {
            server_addr: Some("0.0.0.0:5175".into()),
            ..Default::default()
        };
        assert_eq!(config.effective_server_addr(), "0.0.0.0:5175");
    }

    #[test]
    fn test_validate_values_accepts_valid_server_addr() {
        for addr in &[
            "127.0.0.1:8080",
            "0.0.0.0:5175",
            "127.0.0.1:9999",
            "[::1]:8080",
        ] {
            let config = AppConfig {
                server_addr: Some(addr.to_string()),
                ..Default::default()
            };
            config.validate_values().unwrap();
        }
    }

    #[test]
    fn test_validate_values_rejects_unparseable_server_addr() {
        let config = AppConfig {
            server_addr: Some("not-an-addr".into()),
            ..Default::default()
        };
        let err = config.validate_values().unwrap_err();
        assert!(err.to_string().contains("server_addr"));
        assert!(err.to_string().contains("not-an-addr"));
    }

    #[test]
    fn test_background_highlight_color_is_none_when_unset() {
        let config = AppConfig::default();
        assert_eq!(config.background_highlight_color(), None);
    }

    #[test]
    fn test_background_highlight_color_parses_a_valid_value() {
        let config = AppConfig {
            background_highlight: Some("#2E3440".into()),
            ..Default::default()
        };
        assert_eq!(
            config.background_highlight_color(),
            Some(crate::HexColor {
                r: 46,
                g: 52,
                b: 64
            })
        );
    }

    #[test]
    fn test_background_highlight_color_is_none_for_an_invalid_value() {
        let config = AppConfig {
            background_highlight: Some("blue".into()),
            ..Default::default()
        };
        assert_eq!(config.background_highlight_color(), None);
    }

    #[test]
    fn test_appconfig_omits_background_highlight_when_none() {
        let config = AppConfig::default();
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(!serialized.contains("background_highlight"));
    }

    #[test]
    fn test_appconfig_deserializes_an_invalid_background_highlight_without_losing_other_keys() {
        let deserialized: AppConfig =
            serde_json::from_str(r#"{"background_highlight":"blue","default_card_prefix":"feat"}"#)
                .unwrap();
        assert_eq!(deserialized.default_card_prefix, Some("feat".into()));
        assert_eq!(deserialized.background_highlight, Some("blue".into()));
    }

    #[test]
    fn test_text_color_is_none_when_unset() {
        let config = AppConfig::default();
        assert_eq!(config.primary_text_color(), None);
    }

    #[test]
    fn test_text_color_parses_a_valid_value_case_insensitively() {
        let lower = AppConfig {
            primary_text_color: Some("#d8dee9".into()),
            ..Default::default()
        };
        let upper = AppConfig {
            primary_text_color: Some("#D8DEE9".into()),
            ..Default::default()
        };
        let expected = Some(crate::HexColor {
            r: 0xD8,
            g: 0xDE,
            b: 0xE9,
        });
        assert_eq!(lower.primary_text_color(), expected);
        assert_eq!(upper.primary_text_color(), expected);
    }

    #[test]
    fn test_text_color_is_none_for_an_invalid_value() {
        for raw in ["blue", "#2E3", "2E3440", ""] {
            let config = AppConfig {
                primary_text_color: Some(raw.into()),
                ..Default::default()
            };
            assert_eq!(
                config.primary_text_color(),
                None,
                "expected None for primary_text_color {raw:?}"
            );
        }
    }

    #[test]
    fn test_secondary_text_color_is_none_when_unset() {
        let config = AppConfig::default();
        assert_eq!(config.secondary_text_color(), None);
    }

    #[test]
    fn test_secondary_text_color_parses_a_valid_value_case_insensitively() {
        let lower = AppConfig {
            secondary_text_color: Some("#a0a0a0".into()),
            ..Default::default()
        };
        let upper = AppConfig {
            secondary_text_color: Some("#A0A0A0".into()),
            ..Default::default()
        };
        let expected = Some(crate::HexColor {
            r: 0xA0,
            g: 0xA0,
            b: 0xA0,
        });
        assert_eq!(lower.secondary_text_color(), expected);
        assert_eq!(upper.secondary_text_color(), expected);
    }

    #[test]
    fn test_secondary_text_color_is_none_for_an_invalid_value() {
        for raw in ["grey", "#GGGGGG"] {
            let config = AppConfig {
                secondary_text_color: Some(raw.into()),
                ..Default::default()
            };
            assert_eq!(
                config.secondary_text_color(),
                None,
                "expected None for secondary_text_color {raw:?}"
            );
        }
    }

    #[test]
    fn test_invalid_color_values_is_empty_when_unset_valid_or_empty() {
        assert!(AppConfig::default().invalid_color_values().is_empty());

        let valid = AppConfig {
            background_highlight: Some("#2E3440".into()),
            primary_text_color: Some("#D8DEE9".into()),
            secondary_text_color: Some("#A0A0A0".into()),
            ..Default::default()
        };
        assert!(valid.invalid_color_values().is_empty());

        let empty = AppConfig {
            background_highlight: Some(String::new()),
            primary_text_color: Some(String::new()),
            secondary_text_color: Some(String::new()),
            ..Default::default()
        };
        assert!(
            empty.invalid_color_values().is_empty(),
            "empty means 'built-in default', not invalid"
        );
    }

    #[test]
    fn test_invalid_color_values_reports_each_invalid_key() {
        let config = AppConfig {
            background_highlight: Some("blue".into()),
            primary_text_color: Some("#2E3".into()),
            secondary_text_color: Some("#A0A0A0".into()),
            ..Default::default()
        };
        let invalid = config.invalid_color_values();
        assert_eq!(invalid.len(), 2);
        assert!(invalid
            .iter()
            .any(|(key, _)| *key == "background_highlight"));
        assert!(invalid.iter().any(|(key, _)| *key == "primary_text_color"));
        assert!(
            !invalid
                .iter()
                .any(|(key, _)| *key == "secondary_text_color"),
            "a valid key must not be reported"
        );
        assert!(invalid[0].1.contains("#RRGGBB"), "error names the format");
    }

    #[test]
    fn test_clear_all_colors_resets_every_color_key() {
        let mut config = AppConfig {
            background_highlight: Some("#2E3440".into()),
            primary_text_color: Some("#D8DEE9".into()),
            secondary_text_color: Some("#A0A0A0".into()),
            focused_accent_color: Some("#FF0000".into()),
            accent_color: Some("#00FF00".into()),
            ..Default::default()
        };

        config.clear_all_colors();

        assert_eq!(config.background_highlight, None);
        assert_eq!(config.primary_text_color, None);
        assert_eq!(config.secondary_text_color, None);
        assert_eq!(config.focused_accent_color, None);
        assert_eq!(config.accent_color, None);
        assert!(
            config.invalid_color_values().is_empty(),
            "a cleared config reports no invalid color values"
        );
    }

    #[test]
    fn test_clear_all_colors_leaves_non_color_keys_untouched() {
        let mut config = AppConfig {
            background_highlight: Some("#2E3440".into()),
            focused_accent_color: Some("#FF0000".into()),
            default_card_prefix: Some("feat".into()),
            storage_backend: Some("sqlite".into()),
            ..Default::default()
        };

        config.clear_all_colors();

        assert_eq!(config.background_highlight, None);
        assert_eq!(config.focused_accent_color, None);
        assert_eq!(config.default_card_prefix.as_deref(), Some("feat"));
        assert_eq!(config.storage_backend.as_deref(), Some("sqlite"));
    }

    #[test]
    fn test_appconfig_omits_text_color_keys_when_none() {
        let config = AppConfig::default();
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(!serialized.contains("primary_text_color"));
        assert!(!serialized.contains("secondary_text_color"));
    }

    #[test]
    fn test_appconfig_text_color_keys_round_trip_through_json() {
        let config = AppConfig {
            primary_text_color: Some("#D8DEE9".into()),
            secondary_text_color: Some("#A0A0A0".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.primary_text_color, Some("#D8DEE9".into()));
        assert_eq!(deserialized.secondary_text_color, Some("#A0A0A0".into()));
    }

    #[test]
    fn test_appconfig_deserializes_invalid_text_colors_without_losing_other_keys() {
        let deserialized: AppConfig = serde_json::from_str(
            r##"{"primary_text_color":"blue","secondary_text_color":"#GGGGGG","default_card_prefix":"feat"}"##,
        )
        .unwrap();
        assert_eq!(deserialized.default_card_prefix, Some("feat".into()));
        assert_eq!(deserialized.primary_text_color, Some("blue".into()));
        assert_eq!(deserialized.secondary_text_color, Some("#GGGGGG".into()));
        assert_eq!(deserialized.primary_text_color(), None);
        assert_eq!(deserialized.secondary_text_color(), None);
    }

    #[test]
    fn test_focused_accent_color_is_none_when_unset() {
        let config = AppConfig::default();
        assert_eq!(config.focused_accent_color(), None);
    }

    #[test]
    fn test_focused_accent_color_parses_a_valid_value_case_insensitively() {
        let lower = AppConfig {
            focused_accent_color: Some("#00ff00".into()),
            ..Default::default()
        };
        let upper = AppConfig {
            focused_accent_color: Some("#00FF00".into()),
            ..Default::default()
        };
        let expected = Some(crate::HexColor {
            r: 0,
            g: 0xFF,
            b: 0,
        });
        assert_eq!(lower.focused_accent_color(), expected);
        assert_eq!(upper.focused_accent_color(), expected);
    }

    #[test]
    fn test_focused_accent_color_is_none_for_an_invalid_value() {
        for raw in ["cyan", "#2E3", "00FF00", ""] {
            let config = AppConfig {
                focused_accent_color: Some(raw.into()),
                ..Default::default()
            };
            assert_eq!(
                config.focused_accent_color(),
                None,
                "expected None for focused_accent_color {raw:?}"
            );
        }
    }

    #[test]
    fn test_accent_color_is_none_when_unset() {
        let config = AppConfig::default();
        assert_eq!(config.accent_color(), None);
    }

    #[test]
    fn test_accent_color_parses_a_valid_value_case_insensitively() {
        let lower = AppConfig {
            accent_color: Some("#abcdef".into()),
            ..Default::default()
        };
        let upper = AppConfig {
            accent_color: Some("#ABCDEF".into()),
            ..Default::default()
        };
        let expected = Some(crate::HexColor {
            r: 0xAB,
            g: 0xCD,
            b: 0xEF,
        });
        assert_eq!(lower.accent_color(), expected);
        assert_eq!(upper.accent_color(), expected);
    }

    #[test]
    fn test_accent_color_is_none_for_an_invalid_value() {
        for raw in ["white", "#GGGGGG"] {
            let config = AppConfig {
                accent_color: Some(raw.into()),
                ..Default::default()
            };
            assert_eq!(
                config.accent_color(),
                None,
                "expected None for accent_color {raw:?}"
            );
        }
    }

    #[test]
    fn test_appconfig_omits_accent_color_keys_when_none() {
        let config = AppConfig::default();
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(!serialized.contains("focused_accent_color"));
        assert!(!serialized.contains("accent_color"));
    }

    #[test]
    fn test_appconfig_accent_color_keys_round_trip_through_json() {
        let config = AppConfig {
            focused_accent_color: Some("#00FF00".into()),
            accent_color: Some("#ABCDEF".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.focused_accent_color, Some("#00FF00".into()));
        assert_eq!(deserialized.accent_color, Some("#ABCDEF".into()));
    }

    #[test]
    fn test_appconfig_deserializes_invalid_accent_colors_without_losing_other_keys() {
        let deserialized: AppConfig = serde_json::from_str(
            r##"{"focused_accent_color":"cyan","accent_color":"#GGGGGG","default_card_prefix":"feat"}"##,
        )
        .unwrap();
        assert_eq!(deserialized.default_card_prefix, Some("feat".into()));
        assert_eq!(deserialized.focused_accent_color, Some("cyan".into()));
        assert_eq!(deserialized.accent_color, Some("#GGGGGG".into()));
        assert_eq!(deserialized.focused_accent_color(), None);
        assert_eq!(deserialized.accent_color(), None);
    }

    #[test]
    fn test_invalid_color_values_includes_accent_keys() {
        let config = AppConfig {
            focused_accent_color: Some("cyan".into()),
            accent_color: Some("#GGGGGG".into()),
            ..Default::default()
        };
        let invalid = config.invalid_color_values();
        assert_eq!(invalid.len(), 2);
        assert!(invalid
            .iter()
            .any(|(key, _)| *key == "focused_accent_color"));
        assert!(invalid.iter().any(|(key, _)| *key == "accent_color"));
    }

    #[test]
    fn test_server_addr_round_trips_through_json() {
        let config = AppConfig {
            server_addr: Some("0.0.0.0:5175".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("server_addr"));
        assert!(serialized.contains("0.0.0.0:5175"));
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.server_addr, Some("0.0.0.0:5175".into()));
    }

    #[test]
    fn test_theme_preference_parses_dark_light_and_system() {
        let cfg = |v: &str| AppConfig {
            theme: Some(v.into()),
            ..Default::default()
        };
        assert_eq!(cfg("dark").theme_preference(), ThemePreference::Dark);
        assert_eq!(cfg("light").theme_preference(), ThemePreference::Light);
        assert_eq!(cfg("system").theme_preference(), ThemePreference::System);
    }

    #[test]
    fn test_theme_preference_is_case_insensitive_and_trims_whitespace() {
        let cfg = |v: &str| AppConfig {
            theme: Some(v.into()),
            ..Default::default()
        };
        assert_eq!(cfg("  DARK  ").theme_preference(), ThemePreference::Dark);
        assert_eq!(cfg("Light").theme_preference(), ThemePreference::Light);
    }

    #[test]
    fn test_theme_preference_defaults_to_system_when_unset_or_invalid() {
        assert_eq!(
            AppConfig::default().theme_preference(),
            ThemePreference::System
        );
        let invalid = AppConfig {
            theme: Some("chartreuse".into()),
            ..Default::default()
        };
        assert_eq!(invalid.theme_preference(), ThemePreference::System);
        assert_eq!(invalid.invalid_theme_value(), Some("chartreuse"));
        assert_eq!(AppConfig::default().invalid_theme_value(), None);
        assert_eq!(
            AppConfig {
                theme: Some("dark".into()),
                ..Default::default()
            }
            .invalid_theme_value(),
            None
        );
    }

    #[test]
    fn test_theme_key_round_trips_through_json() {
        let config = AppConfig {
            theme: Some("light".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("\"theme\":\"light\""));
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.theme, Some("light".into()));
    }

    #[test]
    fn test_theme_file_key_round_trips_through_json() {
        let config = AppConfig {
            theme_file: Some("~/themes/mine.toml".into()),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("theme_file"));
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.theme_file, Some("~/themes/mine.toml".into()));
    }

    #[test]
    fn test_colors_key_round_trips_through_json() {
        let mut text = BTreeMap::new();
        text.insert("normal".to_string(), "#FFFFFF".to_string());
        let mut borders = BTreeMap::new();
        borders.insert("focused".to_string(), "#00FFFF".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        colors.insert("borders".to_string(), borders);
        let config = AppConfig {
            colors: Some(colors),
            ..Default::default()
        };
        let serialized = serde_json::to_string(&config).unwrap();
        assert!(serialized.contains("colors"));
        let deserialized: AppConfig = serde_json::from_str(&serialized).unwrap();
        let colors = deserialized.colors.unwrap();
        assert_eq!(
            colors
                .get("text")
                .and_then(|g| g.get("normal"))
                .map(String::as_str),
            Some("#FFFFFF")
        );
        assert_eq!(
            colors
                .get("borders")
                .and_then(|g| g.get("focused"))
                .map(String::as_str),
            Some("#00FFFF")
        );
    }

    #[test]
    fn test_invalid_color_overrides_reports_each_bad_value() {
        let mut text = BTreeMap::new();
        text.insert("normal".to_string(), "#FFFFFF".to_string());
        text.insert("bad".to_string(), "chartreuse".to_string());
        text.insert("empty".to_string(), "".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        let config = AppConfig {
            colors: Some(colors),
            ..Default::default()
        };
        let invalid = config.invalid_color_overrides();
        assert_eq!(invalid.len(), 1);
        assert_eq!(invalid[0].0, "text.bad");
        assert!(invalid[0].1.contains("using the built-in default"));
    }

    #[test]
    fn test_invalid_color_overrides_is_empty_when_absent_or_valid() {
        assert!(AppConfig::default().invalid_color_overrides().is_empty());
        let mut text = BTreeMap::new();
        text.insert("normal".to_string(), "#FFFFFF".to_string());
        let mut colors = BTreeMap::new();
        colors.insert("text".to_string(), text);
        let config = AppConfig {
            colors: Some(colors),
            ..Default::default()
        };
        assert!(config.invalid_color_overrides().is_empty());
    }
}

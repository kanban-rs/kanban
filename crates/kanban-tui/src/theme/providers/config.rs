use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;
use kanban_core::ThemePreference;

/// The explicit `theme` config key. `dark`/`light` pin the mode outright;
/// `system` (and unset or invalid values) return `None` so the detection
/// providers decide.
pub struct ConfigProvider {
    preference: ThemePreference,
}

impl ConfigProvider {
    pub fn new(config: &kanban_core::AppConfig) -> Self {
        Self {
            preference: config.theme_preference(),
        }
    }
}

impl ThemeProvider for ConfigProvider {
    fn name(&self) -> &'static str {
        "config"
    }

    fn detect(&self) -> Option<ThemeMode> {
        match self.preference {
            ThemePreference::Dark => Some(ThemeMode::Dark),
            ThemePreference::Light => Some(ThemeMode::Light),
            ThemePreference::System => None,
        }
    }

    fn priority(&self) -> u8 {
        100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(theme: Option<&str>) -> ConfigProvider {
        ConfigProvider::new(&kanban_core::AppConfig {
            theme: theme.map(str::to_string),
            ..Default::default()
        })
    }

    #[test]
    fn test_config_provider_pins_dark_and_light() {
        assert_eq!(provider(Some("dark")).detect(), Some(ThemeMode::Dark));
        assert_eq!(provider(Some("light")).detect(), Some(ThemeMode::Light));
    }

    #[test]
    fn test_config_provider_defers_on_system_unset_and_invalid() {
        assert_eq!(provider(Some("system")).detect(), None);
        assert_eq!(provider(None).detect(), None);
        assert_eq!(provider(Some("chartreuse")).detect(), None);
    }

    #[test]
    fn test_config_provider_has_highest_priority() {
        assert_eq!(provider(Some("dark")).priority(), 100);
    }
}

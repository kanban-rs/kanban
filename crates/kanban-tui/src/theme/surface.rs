use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;
use crate::theme::resolver::resolve_mode;

/// The central resolved theme mode the application reads. It is produced from
/// the provider chain; the runtime toggle (KAN-1876) layers a session override
/// on top of the resolved mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeSurface {
    mode: ThemeMode,
}

impl ThemeSurface {
    pub fn resolve(providers: &[&dyn ThemeProvider]) -> Self {
        Self {
            mode: resolve_mode(providers),
        }
    }

    pub fn mode(&self) -> ThemeMode {
        self.mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::providers::ConfigProvider;

    #[test]
    fn test_surface_resolves_explicit_config_preference() {
        let config = ConfigProvider::new(&kanban_core::AppConfig {
            theme: Some("light".into()),
            ..Default::default()
        });
        let surface = ThemeSurface::resolve(&[&config]);
        assert_eq!(surface.mode(), ThemeMode::Light);
    }

    #[test]
    fn test_surface_falls_back_to_dark_without_a_config_opinion() {
        let config = ConfigProvider::new(&kanban_core::AppConfig::default());
        let surface = ThemeSurface::resolve(&[&config]);
        assert_eq!(surface.mode(), ThemeMode::Dark);
    }
}

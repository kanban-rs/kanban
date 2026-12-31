use crate::theme::mode::ThemeMode;
use crate::theme::provider::ThemeProvider;
use crate::theme::resolver::resolve_mode;

/// The central resolved theme mode the application reads. It is produced from
/// the provider chain; the runtime toggle (KAN-1876) layers a session override
/// on top of the resolved mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeSurface {
    mode: ThemeMode,
    session_override: Option<ThemeMode>,
}

impl ThemeSurface {
    pub fn resolve(providers: &[&dyn ThemeProvider]) -> Self {
        Self {
            mode: resolve_mode(providers),
            session_override: None,
        }
    }

    /// The effective mode: the session toggle wins over the resolved mode.
    pub fn mode(&self) -> ThemeMode {
        self.session_override.unwrap_or(self.mode)
    }

    /// Flip the session override (dark <-> light). Session-only: it never
    /// touches the config file.
    pub fn toggle(&mut self) {
        let next = match self.mode() {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
        self.session_override = Some(next);
    }

    /// The session override, if the runtime toggle has been used.
    pub fn session_override(&self) -> Option<ThemeMode> {
        self.session_override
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

    #[test]
    fn test_toggle_flips_the_session_mode_dark_to_light_and_back() {
        let mut surface = ThemeSurface::resolve(&[]);
        assert_eq!(surface.mode(), ThemeMode::Dark);
        surface.toggle();
        assert_eq!(surface.mode(), ThemeMode::Light);
        assert_eq!(surface.session_override(), Some(ThemeMode::Light));
        surface.toggle();
        assert_eq!(surface.mode(), ThemeMode::Dark);
    }

    #[test]
    fn test_session_override_beats_the_resolved_mode() {
        let config = ConfigProvider::new(&kanban_core::AppConfig {
            theme: Some("light".into()),
            ..Default::default()
        });
        let mut surface = ThemeSurface::resolve(&[&config]);
        assert_eq!(surface.mode(), ThemeMode::Light);
        surface.toggle();
        assert_eq!(surface.mode(), ThemeMode::Dark);
        assert_eq!(surface.session_override(), Some(ThemeMode::Dark));
    }
}

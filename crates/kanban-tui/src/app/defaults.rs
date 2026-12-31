use super::types::default_store_manager;
use super::{
    AnimationState, App, AppMode, DialogInputState, FilterState, FocusState, LabelManagerState,
    MigrationState, MultiSelectState, PersistenceState, RelationshipState, SelectionHub,
    SprintViewState, StorageBackendChoice, UiState, ViewState,
};
use kanban_core::InputState;
use kanban_domain::Model;
use kanban_view::board_list::BoardList;
use kanban_view::Controller;
use std::sync::{Arc, Mutex};

#[doc(hidden)]
impl Default for App {
    fn default() -> Self {
        Self::test_default()
    }
}

impl App {
    /// A path under the OS temp dir, unique to this test process, that
    /// nothing ever writes to. See [`App::test_default`] for why this must
    /// never resolve to a real file on disk.
    #[doc(hidden)]
    pub fn test_default_configuration_location() -> String {
        std::env::temp_dir()
            .join(format!(
                "kanban-test-default-no-real-config-{}.toml",
                std::process::id()
            ))
            .display()
            .to_string()
    }

    /// The only writer of the app config. The context holds its own copy and
    /// reads prefix defaults from it at allocation, export and import time, so
    /// a write that updates one and not the other splits the session.
    pub(crate) fn set_app_config(&mut self, config: kanban_core::AppConfig) {
        self.ctx.set_app_config(config.clone());
        self.app_config = config.clone();
        // Refresh the cached palette overrides so a theme-file / inline
        // `[colors]` change takes effect without a restart. The resolved mode
        // is a startup-time concern; only the session toggle changes it live.
        self.palette_overrides = Self::resolve_palette_overrides(&config);
    }

    pub fn highlight_bg(&self) -> ratatui::style::Color {
        self.theme()
            .resolve_color(crate::theme::ThemeToken::SelectedBg)
    }

    /// Resolved text styles for the current frame, re-resolved from the active
    /// theme on every call so a config change or toggle takes effect without a
    /// restart.
    pub fn text_styles(&self) -> crate::theme::TextStyles {
        let theme = self.theme();
        crate::theme::TextStyles {
            normal: theme.style(crate::theme::ThemeToken::NormalText),
            secondary: theme.style(crate::theme::ThemeToken::SecondaryText),
        }
    }

    /// Resolved accent styles (box borders and their titles) for the current
    /// frame, re-resolved from the active theme on every call so a config
    /// change or toggle takes effect without a restart.
    pub fn accent_styles(&self) -> crate::theme::AccentStyles {
        let theme = self.theme();
        crate::theme::AccentStyles {
            focused: theme.style(crate::theme::ThemeToken::FocusedBorder),
            unfocused: theme.style(crate::theme::ThemeToken::UnfocusedBorder),
        }
    }

    /// The active [`crate::theme::Theme`] for the current frame: the palette
    /// for the resolved mode (with the session toggle applied), the five
    /// config keys as overrides, and the cached theme-file / inline `[colors]`
    /// palette overrides. Renderers read tokens off this; they never pick raw
    /// colors.
    pub fn theme(&self) -> crate::theme::Theme {
        crate::theme::Theme::for_mode(self.theme_surface.mode())
            .with_overrides(crate::theme::ColorOverrides::from_config(&self.app_config))
            .with_palette_overrides(self.palette_overrides.clone())
    }

    #[doc(hidden)]
    pub fn test_default() -> Self {
        // Leaving configuration_location unset here would make
        // effective_configuration_location fall back to the real
        // $HOME/.config/kanban/config.toml (or KANBAN_CONFIG), which lets a
        // test that edits config and moves to its own location delete or
        // overwrite that real file as a side effect.
        let app_config = kanban_core::AppConfig {
            configuration_location: Some(Self::test_default_configuration_location()),
            ..Default::default()
        };
        let backend = std::sync::Arc::new(kanban_backend_memory::InMemoryStore::new());
        let inner = kanban_service::KanbanContext::open_deferred(backend, app_config.clone());
        let (ctx, _save_rx, save_completion_rx) =
            crate::tui_context::TuiContext::new(inner).expect("TuiContext::new failed");
        Self {
            store_manager: Arc::new(default_store_manager()),
            should_quit: false,
            quit_with_pending: false,
            quit_with_migration: false,
            mode: AppMode::Normal,
            mode_stack: Vec::new(),
            input: InputState::new(),
            ctx,
            app_config,
            selection: SelectionHub::default(),
            board_list: BoardList::new(),
            animation: AnimationState::default(),
            filter: FilterState::default(),
            dialog_input: DialogInputState::default(),
            focus: FocusState::default(),
            persistence: PersistenceState::new(None, save_completion_rx),
            multi_select: MultiSelectState::default(),
            ui_state: UiState::default(),
            sprint_view: SprintViewState::default(),
            view: ViewState::default(),
            model: Model::default(),
            controller: Controller::default(),
            relationship: RelationshipState::default(),
            label_manager: LabelManagerState::default(),
            save_error: None,
            pending_key: None,
            has_data_file: true,
            cli_file_provided: false,
            cli_file_override: false,
            config_storage_backend: "json".into(),
            config_storage_location: "kanban.json".into(),
            original_storage_backend: None,
            original_storage_location: None,
            export_dialog: None,
            migration_state: MigrationState::Idle,
            export_result_rx: None,
            needs_redraw: true,
            error_log: Arc::new(Mutex::new(crate::error_log::ErrorLogState::default())),
            auto_open_seen_count: 0,
            choose_storage_backend: StorageBackendChoice::default(),
            // Empty provider chain: deterministic Dark fallback with no
            // provider side effects (no `gsettings` spawn, no env reads) in
            // tests. Real startup resolves the full chain in `new_with_store`.
            theme_surface: crate::theme::ThemeSurface::resolve(&[]),
            palette_overrides: std::collections::BTreeMap::new(),
        }
    }

    /// Resolve the palette overrides from a config, logging and swallowing a
    /// broken theme file so a bad file degrades to the built-in palette
    /// instead of failing startup.
    pub(crate) fn resolve_palette_overrides(
        config: &kanban_core::AppConfig,
    ) -> std::collections::BTreeMap<crate::theme::ThemeToken, ratatui::style::Color> {
        match crate::theme::resolve_palette_overrides(config) {
            Ok(map) => map,
            Err(e) => {
                tracing::warn!("Ignoring theme file: {e}");
                std::collections::BTreeMap::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_app_config_configuration_location_is_never_the_real_ambient_path() {
        let app = App::test_default();

        assert!(
            app.app_config.configuration_location.is_some(),
            "test_default() must pin configuration_location, or \
             effective_configuration_location falls back to the real \
             $HOME/.config/kanban/config.toml (or KANBAN_CONFIG)"
        );
        assert_ne!(
            app.app_config.configuration_location,
            kanban_service::config::config_path().map(|p| p.display().to_string()),
            "test_default()'s configuration_location must never equal the \
             real ambient config path — a test that edits config and moves \
             to its own location would delete or overwrite that real file"
        );
    }

    #[test]
    fn test_text_styles_accessor_resolves_from_app_config() {
        let mut app = App::test_default();
        let default_styles = app.text_styles();
        assert_eq!(
            default_styles.normal,
            ratatui::style::Style::default().fg(ratatui::style::Color::White)
        );
        assert_eq!(
            default_styles.secondary,
            ratatui::style::Style::default().fg(ratatui::style::Color::DarkGray)
        );

        app.app_config.primary_text_color = Some("#D8DEE9".to_string());
        app.app_config.secondary_text_color = Some("#A0A0A0".to_string());
        let styles = app.text_styles();
        assert_eq!(
            styles.normal,
            ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(0xD8, 0xDE, 0xE9))
        );
        assert_eq!(
            styles.secondary,
            ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(0xA0, 0xA0, 0xA0))
        );

        app.app_config.primary_text_color = Some("blue".to_string());
        assert_eq!(app.text_styles().normal, default_styles.normal);
    }

    #[test]
    fn test_toggle_theme_flips_the_resolved_palette() {
        let mut app = App::test_default();
        // Dark is the default: light ink on a dark terminal.
        assert_eq!(app.theme_surface.mode(), crate::theme::ThemeMode::Dark);
        assert_eq!(
            app.theme().color(crate::theme::ThemeToken::NormalText),
            ratatui::style::Color::White
        );

        app.toggle_theme();

        // The session toggle flips the effective mode and the palette with it.
        assert_eq!(app.theme_surface.mode(), crate::theme::ThemeMode::Light);
        assert_eq!(
            app.theme().color(crate::theme::ThemeToken::NormalText),
            ratatui::style::Color::Black
        );
        // Derived accessors follow the toggled palette on the next frame.
        assert_eq!(
            app.text_styles().normal,
            ratatui::style::Style::default().fg(ratatui::style::Color::Black)
        );
        assert_eq!(
            app.accent_styles().focused,
            ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(0, 128, 128))
        );
    }

    #[test]
    fn test_toggle_theme_is_session_only_and_leaves_config_untouched() {
        let mut app = App::test_default();
        let theme_before = app.app_config.theme.clone();

        app.toggle_theme();
        app.toggle_theme();

        // The toggle only sets a runtime override; the config is never written.
        assert_eq!(app.app_config.theme, theme_before);
        assert_eq!(
            app.theme_surface.session_override(),
            Some(crate::theme::ThemeMode::Dark)
        );
    }
}

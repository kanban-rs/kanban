use super::{
    AnimationState, DialogInputState, FilterState, FocusState, LabelManagerState, MultiSelectState,
    PersistenceState, RelationshipState, SelectionHub, SprintViewState, UiState, ViewState,
};
use crate::app::AppMode;
use crate::tui_context::TuiContext;
use kanban_core::{AppConfig, InputState};
use kanban_domain::Model;
use kanban_service::StoreManager;
use kanban_view::board_list::BoardList;
use kanban_view::Controller;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Builds a `StoreManager` that mirrors the default CLI registry. Backends
/// are registered SQLite first (so locator-based content-sniffing prefers
/// it) and JSON second as a catch-all fallback. Used by [`App::new`] as the
/// default backend configuration.
pub(in crate::app) fn default_store_manager() -> StoreManager {
    let mut registry = kanban_persistence::StoreRegistry::new();
    let mut backends = kanban_backend::KanbanBackendRegistry::new();
    backends.register(Box::new(kanban_persistence_sqlite::SqliteBackendFactory));
    registry.register(Box::new(kanban_persistence_json::JsonStoreFactory));
    backends.register(Box::new(kanban_persistence_json::JsonBackendFactory));
    backends.register(Box::new(kanban_backend_http::HttpBackendFactory));
    StoreManager::new(registry, backends)
}

pub(in crate::app) fn storage_location_for(save_file: &str) -> String {
    if kanban_core::is_remote_locator(save_file) {
        return save_file.to_string();
    }
    let path = std::path::Path::new(save_file);
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    dunce::canonicalize(&resolved)
        .unwrap_or(resolved)
        .display()
        .to_string()
}

pub(in crate::app) fn watcher_target(save_file: &str) -> Option<&str> {
    (!kanban_core::is_remote_locator(save_file)).then_some(save_file)
}

pub struct App {
    pub store_manager: Arc<StoreManager>,
    pub should_quit: bool,
    pub quit_with_pending: bool, // Force quit even if saves are pending (second 'q' press)
    pub quit_with_migration: bool, // Force quit even if migration is in progress (second 'q' press)
    pub mode: AppMode,
    pub mode_stack: Vec<AppMode>,
    pub input: InputState,
    pub ctx: TuiContext,
    pub app_config: AppConfig,
    pub selection: SelectionHub,
    pub board_list: BoardList,
    pub animation: AnimationState,
    pub filter: FilterState,
    pub dialog_input: DialogInputState,
    pub focus: FocusState,
    pub persistence: PersistenceState,
    pub multi_select: MultiSelectState,
    pub ui_state: UiState,
    pub sprint_view: SprintViewState,
    pub view: ViewState,
    pub model: Model,
    pub controller: Controller,
    pub relationship: RelationshipState,
    pub label_manager: LabelManagerState,
    pub save_error: Option<String>,
    pub pending_key: Option<char>,
    pub has_data_file: bool,
    pub cli_file_provided: bool,
    pub cli_file_override: bool,
    pub config_storage_backend: String,
    pub config_storage_location: String,
    pub original_storage_backend: Option<String>,
    pub original_storage_location: Option<String>,
    pub export_dialog: Option<ExportDialogState>,
    pub migration_state: MigrationState,
    pub export_result_rx: Option<tokio::sync::oneshot::Receiver<Result<String, String>>>,
    pub needs_redraw: bool,
    pub error_log: Arc<Mutex<crate::error_log::ErrorLogState>>,
    pub auto_open_seen_count: usize,
    pub(crate) choose_storage_backend: StorageBackendChoice,
    /// The resolved dark/light mode plus the runtime session toggle.
    pub theme_surface: crate::theme::ThemeSurface,
    /// Cached palette overrides from the theme file and inline `[colors]`,
    /// resolved once and refreshed on config change so the theme file is not
    /// re-read every frame.
    pub(crate) palette_overrides:
        std::collections::BTreeMap<crate::theme::ThemeToken, ratatui::style::Color>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum StorageBackendChoice {
    #[default]
    Json,
    Sqlite,
}

impl StorageBackendChoice {
    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::Json => ".json",
            Self::Sqlite => ".sqlite",
        }
    }

    pub(crate) fn toggle(self) -> Self {
        match self {
            Self::Json => Self::Sqlite,
            Self::Sqlite => Self::Json,
        }
    }
}

/// Replaces a known data-file extension on `filename` with `new_ext`, or
/// appends `new_ext` if no known extension is present. Used by the
/// choose-storage dialog when the user toggles between JSON and SQLite.
pub(crate) fn swap_known_extension(filename: &str, new_ext: &str) -> String {
    const KNOWN: &[&str] = &[".json", ".sqlite", ".sqlite3", ".db"];
    for ext in KNOWN {
        if let Some(stem) = filename.strip_suffix(ext) {
            return format!("{}{}", stem, new_ext);
        }
    }
    format!("{}{}", filename, new_ext)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportStep {
    SelectBoards,
    ExportOptions,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ExportFormat {
    #[default]
    Json,
    Sqlite,
}

#[derive(Debug, Clone)]
pub struct ExportDialogState {
    pub board_ids: Vec<Uuid>,
    pub board_selections: Vec<bool>,
    pub cursor: usize,
    pub step: ExportStep,
    pub format: ExportFormat,
    pub filename: String,
}

impl ExportDialogState {
    pub fn new(board_ids: Vec<Uuid>) -> Self {
        Self::from_selection(&board_ids, &HashSet::new())
    }

    /// Seeds the dialog's checkboxes from `preselected` (the projects panel's
    /// current multi-selection) when non-empty, else falls back to none
    /// checked — today's "pick manually" default.
    pub fn from_selection(all_live_board_ids: &[Uuid], preselected: &HashSet<Uuid>) -> Self {
        let board_ids = all_live_board_ids.to_vec();
        let board_selections = if preselected.is_empty() {
            vec![false; board_ids.len()]
        } else {
            board_ids
                .iter()
                .map(|id| preselected.contains(id))
                .collect()
        };
        Self {
            board_ids,
            board_selections,
            cursor: 0,
            step: ExportStep::SelectBoards,
            format: ExportFormat::default(),
            filename: "export.json".to_string(),
        }
    }

    pub fn toggle(&mut self, index: usize) {
        if let Some(selected) = self.board_selections.get_mut(index) {
            *selected = !*selected;
        }
    }

    pub fn select_all(&mut self) {
        let all_selected = self.board_selections.iter().all(|&s| s);
        for s in &mut self.board_selections {
            *s = !all_selected;
        }
    }

    pub fn any_selected(&self) -> bool {
        self.board_selections.iter().any(|&s| s)
    }
}

pub enum MigrationState {
    Idle,
    Migrating {
        // Boxed to keep the enum small: `AppConfig` is by far the largest field
        // and the `Idle` variant carries nothing (clippy::large_enum_variant).
        old_config: Box<AppConfig>,
        old_storage_location: String,
        result_rx: tokio::sync::oneshot::Receiver<Result<bool, String>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardField {
    Title,
    Description,
}

pub enum BoardField {
    Name,
    Description,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tui_store_manager_routes_an_http_locator_to_the_http_backend() {
        let manager = default_store_manager();
        assert_eq!(
            manager.detect_backend("http://127.0.0.1:9"),
            Some("http".to_string())
        );
        assert_eq!(
            manager.detect_backend("https://example.com/boards"),
            Some("http".to_string())
        );
        assert_eq!(manager.backend_names(), vec!["sqlite", "json", "http"]);
    }

    #[test]
    fn test_a_remote_save_file_keeps_its_scheme_in_the_storage_location() {
        assert_eq!(
            storage_location_for("http://127.0.0.1:3000"),
            "http://127.0.0.1:3000"
        );
        let out = storage_location_for("boards.json");
        assert!(std::path::Path::new(&out).is_absolute());
    }

    #[test]
    fn test_a_remote_save_file_has_no_file_watcher_target() {
        assert!(watcher_target("http://127.0.0.1:3000").is_none());
        assert!(watcher_target("https://example.com/boards").is_none());
        assert_eq!(watcher_target("/tmp/boards.json"), Some("/tmp/boards.json"));
    }

    #[test]
    fn test_swap_known_extension_table() {
        let cases = [
            // Primary swap
            ("boards.json", ".sqlite", "boards.sqlite"),
            ("boards.sqlite", ".json", "boards.json"),
            // Alternative SQLite extensions are recognised
            ("boards.sqlite3", ".json", "boards.json"),
            ("boards.db", ".json", "boards.json"),
            // No known extension → append
            ("boards", ".sqlite", "boards.sqlite"),
            // Empty input → returns just the new extension. The dialog
            // pre-fills "boards.json" so this is unreachable in practice;
            // documented for the helper's stand-alone behaviour.
            ("", ".json", ".json"),
            // Multi-dot stems are preserved
            ("foo.tar.json", ".sqlite", "foo.tar.sqlite"),
            // Known list is lowercase-only — uppercase extensions are
            // not recognised and the new extension is appended.
            ("FOO.JSON", ".sqlite", "FOO.JSON.sqlite"),
        ];

        for (input, ext, expected) in cases {
            assert_eq!(
                swap_known_extension(input, ext),
                expected,
                "swap_known_extension({:?}, {:?})",
                input,
                ext
            );
        }
    }
}

pub mod mode;
pub use mode::{AppMode, DialogMode};

pub mod focus;
pub use focus::{BoardFocus, CardFocus, Focus, FocusState, SettingsFocus};

pub mod sprint_view;
pub use sprint_view::{SprintTaskPanel, SprintViewState};

pub mod animation;
pub use animation::{AnimationState, CardAnimation};

pub mod selection;
pub use selection::SelectionHub;

pub mod settings;
pub use settings::{ConfigRow, ConfigRowId};

pub use kanban_view::filter_state::FilterState;

pub mod multi_select;
pub use multi_select::MultiSelectState;

pub mod dialog_input;
pub use dialog_input::DialogInputState;

pub mod relationship;
pub use relationship::RelationshipState;

pub mod label_manager;
pub use label_manager::{LabelAction, LabelItem, LabelManagerState, LabelRow, ManagedCard};

pub mod view;
pub use view::ViewState;

pub mod persistence;
pub use persistence::{FreshnessSource, PersistenceState};

pub mod ui_state;
pub use ui_state::UiState;

mod types;
pub(crate) use types::{swap_known_extension, StorageBackendChoice};
pub use types::{
    App, BoardField, CardField, ExportDialogState, ExportFormat, ExportStep, MigrationState,
};

mod animation_tick;
mod card_selection;
mod clipboard;
mod command_execution;
mod defaults;
mod dialog;
mod error_log_view;
mod export_import;
mod file_io;
mod freshness;
mod input_router;
mod keybindings;
mod lifecycle;
mod main_loop;
pub use main_loop::size_changed;
mod mode_stack;
mod query;
mod reload_watch;
mod remote_change;
mod sprint_management;
mod ui_feedback;
mod view_management;
mod view_scope;
pub use view_scope::ViewScope;

#[cfg(test)]
mod dialog_tests;
#[cfg(test)]
mod input_router_tests;
#[cfg(test)]
mod lifecycle_tests;

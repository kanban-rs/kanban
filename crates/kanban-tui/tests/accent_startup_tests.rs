use kanban_tui::error_log::InMemoryLogLayer;
use kanban_tui::App;
use ratatui::style::{Color, Style};
use std::sync::{Arc, Mutex};
use tracing::instrument::WithSubscriber;
use tracing_subscriber::layer::SubscriberExt;

fn test_store_manager() -> kanban_service::StoreManager {
    let registry = kanban_persistence::StoreRegistry::new();
    let backends = kanban_backend::KanbanBackendRegistry::new();
    kanban_service::StoreManager::new(registry, backends)
}

async fn startup(
    config: kanban_core::AppConfig,
) -> (App, Arc<Mutex<kanban_tui::error_log::ErrorLogState>>) {
    let sm = test_store_manager();
    let log = Arc::new(Mutex::new(kanban_tui::error_log::ErrorLogState::default()));
    let subscriber = tracing_subscriber::registry().with(InMemoryLogLayer::new(Arc::clone(&log)));

    match App::new_with_store_and_config(sm, None, config)
        .with_subscriber(subscriber)
        .await
    {
        Ok((app, _save_rx)) => (app, log),
        Err(e) => panic!("expected startup to succeed, got: {e}"),
    }
}

fn config_in(dir: &tempfile::TempDir) -> String {
    dir.path().join("config.toml").to_string_lossy().to_string()
}

fn warnings_containing(
    log: &Arc<Mutex<kanban_tui::error_log::ErrorLogState>>,
    needle: &str,
) -> usize {
    log.lock()
        .unwrap()
        .entries
        .iter()
        .filter(|e| e.message.contains(needle))
        .count()
}

#[tokio::test]
async fn test_startup_with_invalid_accent_colors_logs_one_warning_per_key_and_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let config = kanban_core::AppConfig {
        configuration_location: Some(config_in(&dir)),
        focused_accent_color: Some("cyan".to_string()),
        unfocused_accent_color: Some("#2E3".to_string()),
        ..Default::default()
    };

    let (app, log) = startup(config).await;

    assert_eq!(
        warnings_containing(&log, "Ignoring focused_accent_color"),
        1,
        "expected one warning for focused_accent_color, log: {:?}",
        log.lock().unwrap().entries
    );
    assert_eq!(
        warnings_containing(&log, "Ignoring unfocused_accent_color"),
        1,
        "expected one warning for unfocused_accent_color, log: {:?}",
        log.lock().unwrap().entries
    );
    {
        let state = log.lock().unwrap();
        assert_eq!(
            state.error_count, 0,
            "invalid accent colors must not auto-open the F12 panel"
        );
        assert!(
            state
                .entries
                .iter()
                .all(|e| matches!(e.level, kanban_tui::error_log::LogLevel::Warn)),
            "expected Warn-level entries only"
        );
    }
    assert_eq!(
        app.accent_styles().focused,
        Style::default().fg(Color::Cyan)
    );
    assert_eq!(
        app.accent_styles().unfocused,
        Style::default().fg(Color::White)
    );
}

#[tokio::test]
async fn test_startup_with_valid_accent_colors_logs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let config = kanban_core::AppConfig {
        configuration_location: Some(config_in(&dir)),
        focused_accent_color: Some("#FF0000".to_string()),
        unfocused_accent_color: Some("#00FF00".to_string()),
        ..Default::default()
    };

    let (app, log) = startup(config).await;

    assert_eq!(warnings_containing(&log, "focused_accent_color"), 0);
    assert_eq!(warnings_containing(&log, "unfocused_accent_color"), 0);
    assert_eq!(
        app.accent_styles().focused,
        Style::default().fg(Color::Rgb(0xFF, 0x00, 0x00))
    );
}

#[tokio::test]
async fn test_startup_with_empty_accent_values_logs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let config = kanban_core::AppConfig {
        configuration_location: Some(config_in(&dir)),
        focused_accent_color: Some(String::new()),
        unfocused_accent_color: Some(String::new()),
        ..Default::default()
    };

    let (_app, log) = startup(config).await;

    assert_eq!(
        warnings_containing(&log, "focused_accent_color"),
        0,
        "empty means the built-in default, not an error"
    );
}

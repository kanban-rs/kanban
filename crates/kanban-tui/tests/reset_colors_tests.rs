use kanban_tui::app::SettingsFocus;
use kanban_tui::components::BannerVariant;
use kanban_tui::keybindings::{
    settings::SettingsViewProvider, KeybindingAction, KeybindingProvider,
};
use kanban_tui::App;

/// Build a Settings-mode app whose config file on disk holds a non-trivial set
/// of color keys plus one non-color key, so a reset is observable in both the
/// in-memory config and the persisted file.
fn app_with_colors(path: &std::path::Path, file_body: &str) -> App {
    std::fs::write(path, file_body).unwrap();
    let mut app = App::test_default();
    let mut cfg = kanban_service::config::load_from(path);
    cfg.configuration_location = Some(path.display().to_string());
    app.app_config = cfg;
    app.focus.active = kanban_tui::app::Focus::Boards;
    app.handle_open_settings();
    app
}

#[test]
fn test_reset_colors_clears_every_color_key_in_memory_persists_and_shows_success_banner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = app_with_colors(
        &path,
        "background_highlight = \"#2E3440\"\n\
         primary_text_color = \"#D8DEE9\"\n\
         secondary_text_color = \"#A0A0A0\"\n\
         focused_accent_color = \"#FF0000\"\n\
         unfocused_accent_color = \"#00FF00\"\n\
         default_card_prefix = \"feat\"\n",
    );

    app.reset_colors();

    // In-memory config is reset; the non-color key survives.
    assert_eq!(app.app_config.background_highlight, None);
    assert_eq!(app.app_config.primary_text_color, None);
    assert_eq!(app.app_config.secondary_text_color, None);
    assert_eq!(app.app_config.focused_accent_color, None);
    assert_eq!(app.app_config.unfocused_accent_color, None);
    assert_eq!(app.app_config.default_card_prefix.as_deref(), Some("feat"));

    // The reset is persisted to disk; the non-color key survives there too.
    let loaded = kanban_service::config::load_from(&path);
    assert_eq!(loaded.background_highlight, None);
    assert_eq!(loaded.primary_text_color, None);
    assert_eq!(loaded.secondary_text_color, None);
    assert_eq!(loaded.focused_accent_color, None);
    assert_eq!(loaded.unfocused_accent_color, None);
    assert_eq!(loaded.default_card_prefix.as_deref(), Some("feat"));

    // The user gets a success banner.
    let banner = app.ui_state.banner.clone().expect("expected a banner");
    assert_eq!(banner.variant, BannerVariant::Success);
    assert!(
        banner.message.to_lowercase().contains("reset"),
        "message: {}",
        banner.message
    );
}

#[test]
fn test_reset_colors_via_keybinding_action_dispatch_resets_every_color() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = app_with_colors(
        &path,
        "primary_text_color = \"#D8DEE9\"\nunfocused_accent_color = \"#00FF00\"\n",
    );

    app.execute_action(&KeybindingAction::ResetColors);

    assert_eq!(app.app_config.primary_text_color, None);
    assert_eq!(app.app_config.unfocused_accent_color, None);
}

#[test]
fn test_settings_keybinding_provider_lists_reset_colors_on_the_r_key() {
    let provider = SettingsViewProvider::new(SettingsFocus::Configuration);
    let context = provider.get_context();
    let reset = context
        .bindings
        .iter()
        .find(|b| b.action == KeybindingAction::ResetColors)
        .expect("the Settings provider must list a ResetColors binding");
    assert_eq!(reset.key, "r");
}

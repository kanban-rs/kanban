use kanban_tui::app::focus::Focus;
use kanban_tui::components::BannerVariant;
use kanban_tui::App;
use ratatui::style::{Color, Style};

fn settings_app(path: &std::path::Path, file_body: Option<&str>) -> App {
    if let Some(body) = file_body {
        std::fs::write(path, body).unwrap();
    }
    let mut app = App::test_default();
    let mut cfg = kanban_service::config::load_from(path);
    cfg.configuration_location = Some(path.display().to_string());
    cfg.editing_format = Some("json".to_string());
    app.app_config = cfg;
    app.focus.active = Focus::Boards;
    app.handle_open_settings();
    app
}

fn edit(app: &mut App, from: &str, to: &str) {
    let (format, sent) = app.config_editor_buffer();
    assert!(sent.contains(from), "editor buffer lacks {from:?}:\n{sent}");
    app.finish_config_edit(&format, &sent, Ok(Some(sent.replacen(from, to, 1))));
}

#[test]
fn test_editor_buffer_lists_the_accent_colors_as_the_default_hexes_when_unset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let app = settings_app(&path, None);
    let (_, sent) = app.config_editor_buffer();
    assert!(
        sent.contains("\"focused_accent_color\": \"#00FFFF\""),
        "buffer:\n{sent}"
    );
    assert!(
        sent.contains("\"unfocused_accent_color\": \"#FFFFFF\""),
        "buffer:\n{sent}"
    );
}

#[test]
fn test_editor_edit_sets_accent_colors_saves_them_uppercase_and_applies_them() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = settings_app(&path, Some("default_card_prefix = \"feat\"\n"));

    edit(
        &mut app,
        "\"focused_accent_color\": \"#00FFFF\"",
        "\"focused_accent_color\": \"#ff0000\"",
    );
    let (format, sent) = app.config_editor_buffer();
    app.finish_config_edit(
        &format,
        &sent,
        Ok(Some(sent.replacen(
            "\"unfocused_accent_color\": \"#FFFFFF\"",
            "\"unfocused_accent_color\": \"#00ff00\"",
            1,
        ))),
    );

    assert!(
        !matches!(
            &app.ui_state.banner,
            Some(b) if b.variant == BannerVariant::Error
        ),
        "banner: {:?}",
        app.ui_state.banner
    );
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(
        saved.contains("focused_accent_color = \"#FF0000\""),
        "saved:\n{saved}"
    );
    assert!(
        saved.contains("unfocused_accent_color = \"#00FF00\""),
        "saved:\n{saved}"
    );
    assert_eq!(
        app.app_config.focused_accent_color.as_deref(),
        Some("#FF0000")
    );
    assert_eq!(
        app.app_config.unfocused_accent_color.as_deref(),
        Some("#00FF00")
    );
    assert_eq!(
        app.accent_styles().focused,
        Style::default().fg(Color::Rgb(0xFF, 0x00, 0x00))
    );
    assert_eq!(
        app.accent_styles().unfocused,
        Style::default().fg(Color::Rgb(0x00, 0xFF, 0x00))
    );
}

#[test]
fn test_editor_edit_emptying_an_accent_color_resets_it_to_the_built_in_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = settings_app(&path, Some("focused_accent_color = \"#FF0000\"\n"));

    edit(
        &mut app,
        "\"focused_accent_color\": \"#FF0000\"",
        "\"focused_accent_color\": \"\"",
    );

    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(
        !saved.contains("focused_accent_color = "),
        "saved:\n{saved}"
    );
    assert_eq!(app.app_config.focused_accent_color, None);
    assert_eq!(
        app.accent_styles().focused,
        Style::default().fg(Color::Cyan)
    );
}

#[test]
fn test_editor_edit_with_an_invalid_accent_color_is_rejected_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let file_body = "focused_accent_color = \"#FF0000\"\ndefault_card_prefix = \"feat\"\n";
    let mut app = settings_app(&path, Some(file_body));
    let before = std::fs::read(&path).unwrap();

    edit(&mut app, "\"#FF0000\"", "\"#2E3\"");

    let banner = app
        .ui_state
        .banner
        .clone()
        .expect("expected an error banner");
    assert_eq!(banner.variant, BannerVariant::Error);
    assert!(
        banner.message.contains("focused_accent_color"),
        "message: {}",
        banner.message
    );
    let after = std::fs::read(&path).unwrap();
    assert_eq!(
        before, after,
        "file must be byte-identical after a rejected edit"
    );
    assert_eq!(
        app.app_config.focused_accent_color.as_deref(),
        Some("#FF0000")
    );
}

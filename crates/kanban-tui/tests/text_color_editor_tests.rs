use kanban_tui::app::focus::Focus;
use kanban_tui::components::BannerVariant;
use kanban_tui::App;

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
fn test_editor_buffer_lists_the_text_colors_as_the_default_hexes_when_unset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let app = settings_app(&path, None);
    let (_, sent) = app.config_editor_buffer();
    assert!(
        sent.contains("\"primary_text_color\": \"#FFFFFF\""),
        "buffer:\n{sent}"
    );
    assert!(
        sent.contains("\"secondary_text_color\": \"#808080\""),
        "buffer:\n{sent}"
    );
}

#[test]
fn test_editor_edit_sets_text_colors_saves_them_uppercase_and_applies_them() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = settings_app(&path, Some("default_card_prefix = \"feat\"\n"));

    edit(
        &mut app,
        "\"primary_text_color\": \"#FFFFFF\"",
        "\"primary_text_color\": \"#d8dee9\"",
    );
    let (format, sent) = app.config_editor_buffer();
    app.finish_config_edit(
        &format,
        &sent,
        Ok(Some(sent.replacen(
            "\"secondary_text_color\": \"#808080\"",
            "\"secondary_text_color\": \"#a0a0a0\"",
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
        saved.contains("primary_text_color = \"#D8DEE9\""),
        "saved:\n{saved}"
    );
    assert!(
        saved.contains("secondary_text_color = \"#A0A0A0\""),
        "saved:\n{saved}"
    );
    assert_eq!(
        app.app_config.primary_text_color.as_deref(),
        Some("#D8DEE9")
    );
    assert_eq!(
        app.app_config.secondary_text_color.as_deref(),
        Some("#A0A0A0")
    );
    assert_eq!(
        app.text_styles().normal,
        ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(0xD8, 0xDE, 0xE9))
    );
    assert_eq!(
        app.text_styles().secondary,
        ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(0xA0, 0xA0, 0xA0))
    );
}

#[test]
fn test_editor_edit_emptying_a_text_color_resets_it_to_the_built_in_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut app = settings_app(&path, Some("primary_text_color = \"#D8DEE9\"\n"));

    edit(
        &mut app,
        "\"primary_text_color\": \"#D8DEE9\"",
        "\"primary_text_color\": \"\"",
    );

    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(!saved.contains("primary_text_color = "), "saved:\n{saved}");
    assert_eq!(app.app_config.primary_text_color, None);
    assert_eq!(
        app.text_styles().normal,
        ratatui::style::Style::default().fg(ratatui::style::Color::White)
    );
}

#[test]
fn test_editor_edit_with_an_invalid_text_color_is_rejected_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let file_body = "primary_text_color = \"#D8DEE9\"\ndefault_card_prefix = \"feat\"\n";
    let mut app = settings_app(&path, Some(file_body));
    let before = std::fs::read(&path).unwrap();

    edit(&mut app, "\"#D8DEE9\"", "\"#2E3\"");

    let banner = app
        .ui_state
        .banner
        .clone()
        .expect("expected an error banner");
    assert_eq!(banner.variant, BannerVariant::Error);
    assert!(
        banner.message.contains("primary_text_color"),
        "message: {}",
        banner.message
    );
    let after = std::fs::read(&path).unwrap();
    assert_eq!(
        before, after,
        "file must be byte-identical after a rejected edit"
    );
    assert_eq!(
        app.app_config.primary_text_color.as_deref(),
        Some("#D8DEE9")
    );
}

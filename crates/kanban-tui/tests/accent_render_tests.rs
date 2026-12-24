use kanban_domain::{CreateCardOptions, KanbanOperations};
use kanban_tui::app::focus::Focus;
use kanban_tui::App;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::Terminal;

fn seed_app() -> App {
    let mut app = App::test_default();
    let board = app.ctx.create_board("Board".to_string(), None).unwrap();
    let col = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();
    app.ctx
        .create_card(
            board.id,
            col.id,
            "Card A".to_string(),
            CreateCardOptions::default(),
        )
        .unwrap();
    app.selection.active_board_id = Some(board.id);
    app.reload_model();
    app.prepare_frame();
    // Focus::Cards focuses the Tasks panel; the Projects panel is unfocused.
    app.focus.active = Focus::Cards;
    app
}

fn render_buffer(app: &mut App) -> ratatui::buffer::Buffer {
    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            kanban_tui::ui::render(app, frame);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn row_text(buffer: &ratatui::buffer::Buffer, y: u16) -> String {
    let mut row = String::new();
    for x in 0..buffer.area.width {
        row.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
    }
    row
}

/// x of the first character of `needle` on row `y`.
fn find_substr_x(buffer: &ratatui::buffer::Buffer, y: u16, needle: &str) -> u16 {
    let row = row_text(buffer, y);
    let byte = row
        .find(needle)
        .unwrap_or_else(|| panic!("row {y} does not contain {needle:?}: {row:?}"));
    // convert byte offset to char index (symbols may be multi-byte)
    row[..byte].chars().count() as u16
}

/// x coordinates of every `symbol` on row `y`.
fn find_symbol_xs(buffer: &ratatui::buffer::Buffer, y: u16, symbol: &str) -> Vec<u16> {
    let row = row_text(buffer, y);
    row.match_indices(symbol)
        .map(|(byte, _)| row[..byte].chars().count() as u16)
        .collect()
}

fn fg_at(buffer: &ratatui::buffer::Buffer, x: u16, y: u16) -> Color {
    buffer.cell((x, y)).unwrap().fg
}

#[test]
fn test_configured_focused_accent_reaches_the_focused_panel_border_and_title() {
    let mut app = seed_app();
    app.app_config.focused_accent_color = Some("#FF0000".to_string());
    let buffer = render_buffer(&mut app);
    let expected = Color::Rgb(0xFF, 0x00, 0x00);

    // The Tasks panel is focused: its top-left corner and its title carry the accent.
    let tasks_corner = find_symbol_xs(&buffer, 0, "┌");
    assert!(tasks_corner.len() >= 2, "expected two top corners");
    assert_eq!(fg_at(&buffer, *tasks_corner.last().unwrap(), 0), expected);

    let tasks_title_x = find_substr_x(&buffer, 0, "Tasks");
    assert_eq!(fg_at(&buffer, tasks_title_x, 0), expected);

    // The unfocused Projects panel is untouched by the focused accent.
    assert_eq!(fg_at(&buffer, 0, 0), Color::White);
}

#[test]
fn test_configured_unfocused_accent_reaches_the_unfocused_panel_border_and_title() {
    let mut app = seed_app();
    app.app_config.unfocused_accent_color = Some("#00FF00".to_string());
    let buffer = render_buffer(&mut app);
    let expected = Color::Rgb(0x00, 0xFF, 0x00);

    // The Projects panel is unfocused: its corner and title carry the accent.
    assert_eq!(fg_at(&buffer, 0, 0), expected);
    let projects_title_x = find_substr_x(&buffer, 0, "Projects");
    assert_eq!(fg_at(&buffer, projects_title_x, 0), expected);

    // The focused Tasks panel is untouched by the unfocused accent.
    let tasks_corner = find_symbol_xs(&buffer, 0, "┌");
    assert_eq!(
        fg_at(&buffer, *tasks_corner.last().unwrap(), 0),
        Color::Cyan
    );
}

#[test]
fn test_unset_accent_colors_render_the_built_in_defaults() {
    let mut app = seed_app();
    let buffer = render_buffer(&mut app);

    // Unfocused Projects panel: built-in white; focused Tasks panel: built-in cyan.
    assert_eq!(fg_at(&buffer, 0, 0), Color::White);
    let tasks_corner = find_symbol_xs(&buffer, 0, "┌");
    assert_eq!(
        fg_at(&buffer, *tasks_corner.last().unwrap(), 0),
        Color::Cyan
    );
}

#[test]
fn test_invalid_accent_colors_fall_back_to_the_built_in_defaults() {
    let mut app = seed_app();
    app.app_config.focused_accent_color = Some("cyan".to_string());
    app.app_config.unfocused_accent_color = Some("#2E3".to_string());
    let buffer = render_buffer(&mut app);

    assert_eq!(
        fg_at(&buffer, 0, 0),
        Color::White,
        "invalid unfocused_accent_color must fall back to the built-in default"
    );
    let tasks_corner = find_symbol_xs(&buffer, 0, "┌");
    assert_eq!(
        fg_at(&buffer, *tasks_corner.last().unwrap(), 0),
        Color::Cyan,
        "invalid focused_accent_color must fall back to the built-in default"
    );
}

#[test]
fn test_accent_styles_resolution_is_a_pure_function_of_the_app_config() {
    let mut app = seed_app();
    let unset = app.accent_styles();

    let config = kanban_core::AppConfig {
        focused_accent_color: Some("#FF0000".to_string()),
        unfocused_accent_color: Some("#00FF00".to_string()),
        ..Default::default()
    };
    let configured = kanban_tui::theme::accent_styles(&config);

    assert_ne!(unset.focused, configured.focused);
    assert_ne!(unset.unfocused, configured.unfocused);

    app.app_config = config;
    assert_eq!(app.accent_styles(), configured);
}

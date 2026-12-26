use kanban_core::AppConfig;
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
    let card_a = app
        .ctx
        .create_card(
            board.id,
            col.id,
            "Card A".to_string(),
            CreateCardOptions::default(),
        )
        .unwrap();
    app.ctx
        .create_card(
            board.id,
            col.id,
            "Card B".to_string(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let sprint = app
        .ctx
        .create_sprint(board.id, None, Some("Sprint 1".to_string()))
        .unwrap();
    app.ctx.assign_card_to_sprint(card_a.id, sprint.id).unwrap();

    app.selection.active_board_id = Some(board.id);

    app.reload_model();
    app.prepare_frame();
    app.focus.active = Focus::Cards;
    app.view
        .strategy
        .get_active_task_list_mut()
        .unwrap()
        .set_selected_index(Some(0));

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

fn find_row_containing(buffer: &ratatui::buffer::Buffer, needle: &str) -> u16 {
    for y in 0..buffer.area.height {
        let mut row = String::new();
        for x in 0..buffer.area.width {
            row.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
        }
        if row.contains(needle) {
            return y;
        }
    }
    panic!("row containing {needle:?} not found in buffer");
}

fn find_col_containing(buffer: &ratatui::buffer::Buffer, y: u16, needle: &str) -> u16 {
    for x in 0..buffer.area.width {
        if buffer
            .cell((x, y))
            .map(|c| c.symbol() == needle)
            .unwrap_or(false)
        {
            return x;
        }
    }
    panic!("column containing {needle:?} not found on row {y}");
}

#[test]
fn test_unconfigured_primary_text_renders_terminal_white() {
    let mut app = seed_app();
    let buffer = render_buffer(&mut app);
    let row = find_row_containing(&buffer, "Card A");
    let title_col = find_col_containing(&buffer, row, "C");
    assert_eq!(buffer.cell((title_col, row)).unwrap().fg, Color::White);
}

#[test]
fn test_configured_text_color_reaches_a_rendered_card_list_item() {
    let mut app = seed_app();
    app.app_config.primary_text_color = Some("#D8DEE9".to_string());

    let buffer = render_buffer(&mut app);
    let row = find_row_containing(&buffer, "Card A");
    let expected = Color::Rgb(0xD8, 0xDE, 0xE9);

    let checkbox_col = find_col_containing(&buffer, row, "[");
    assert_eq!(
        buffer.cell((checkbox_col, row)).unwrap().fg,
        expected,
        "checkbox cell"
    );

    let title_col = find_col_containing(&buffer, row, "C");
    assert_eq!(
        buffer.cell((title_col, row)).unwrap().fg,
        expected,
        "title cell"
    );
}

#[test]
fn test_configured_secondary_text_color_reaches_a_rendered_card_list_item() {
    let mut app = seed_app();
    app.app_config.secondary_text_color = Some("#A0A0A0".to_string());

    let buffer = render_buffer(&mut app);
    let row = find_row_containing(&buffer, "Card A");
    let expected = Color::Rgb(0xA0, 0xA0, 0xA0);

    let suffix_col = find_col_containing(&buffer, row, "(");
    assert_eq!(
        buffer.cell((suffix_col, row)).unwrap().fg,
        expected,
        "sprint suffix cell"
    );

    let title_col = find_col_containing(&buffer, row, "C");
    assert_ne!(
        buffer.cell((title_col, row)).unwrap().fg,
        expected,
        "primary text must not pick up the secondary colour"
    );
}

#[test]
fn test_invalid_text_colors_fall_back_to_the_built_in_defaults() {
    let mut app = seed_app();
    app.app_config.primary_text_color = Some("blue".to_string());
    app.app_config.secondary_text_color = Some("#2E3".to_string());

    let buffer = render_buffer(&mut app);
    let row = find_row_containing(&buffer, "Card A");

    let title_col = find_col_containing(&buffer, row, "C");
    assert_eq!(
        buffer.cell((title_col, row)).unwrap().fg,
        Color::White,
        "invalid primary_text_color must fall back to the built-in default"
    );

    let suffix_col = find_col_containing(&buffer, row, "(");
    assert_eq!(
        buffer.cell((suffix_col, row)).unwrap().fg,
        Color::DarkGray,
        "invalid secondary_text_color must fall back to the built-in default"
    );
}

#[test]
fn test_text_styles_resolution_is_a_pure_function_of_the_app_config() {
    let mut app = seed_app();
    let unset = app.text_styles();

    let config = AppConfig {
        primary_text_color: Some("#D8DEE9".to_string()),
        secondary_text_color: Some("#A0A0A0".to_string()),
        ..Default::default()
    };
    let configured = kanban_tui::theme::text_styles(&config);

    assert_ne!(unset.normal, configured.normal);
    assert_ne!(unset.secondary, configured.secondary);

    app.app_config = config;
    assert_eq!(app.text_styles(), configured);
}

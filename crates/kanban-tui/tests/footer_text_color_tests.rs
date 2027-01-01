use kanban_tui::app::focus::Focus;
use kanban_tui::App;
use ratatui::{backend::TestBackend, layout::Rect, Terminal};

const PRIMARY: ratatui::style::Color = ratatui::style::Color::Rgb(0xFF, 0x00, 0xFF);
const SECONDARY: ratatui::style::Color = ratatui::style::Color::Rgb(0x00, 0xFF, 0x00);

fn render_footer(app: &App) -> ratatui::buffer::Buffer {
    let backend = TestBackend::new(120, 3);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            let area = Rect::new(0, 0, 120, 3);
            kanban_tui::components::render_footer(app, frame, area);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn configured_app() -> App {
    let mut app = App::test_default();
    app.app_config.primary_text_color = Some("#FF00FF".to_string());
    app.app_config.secondary_text_color = Some("#00FF00".to_string());
    app.focus.active = Focus::Boards;
    app
}

fn row_string(buffer: &ratatui::buffer::Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "))
        .collect()
}

#[test]
fn test_footer_border_keeps_the_built_in_style_when_text_colors_are_configured() {
    let app = configured_app();
    let buffer = render_footer(&app);

    // Top border row: every border character must keep the built-in
    // de-emphasized style, never the configured secondary colour.
    let built_in_secondary = ratatui::style::Style::default().fg(ratatui::style::Color::DarkGray);
    for x in 0..buffer.area.width {
        let cell = buffer.cell((x, 0)).unwrap();
        assert_eq!(
            cell.fg,
            built_in_secondary.fg.unwrap(),
            "footer border cell {x} must not take the configured secondary colour"
        );
    }
}

#[test]
fn test_footer_keybinding_keys_use_primary_and_descriptions_use_secondary() {
    let app = configured_app();
    let buffer = render_footer(&app);

    let row = (0..buffer.area.height)
        .find(|y| row_string(&buffer, *y).contains("q: quit"))
        .expect("footer row with the quit keybinding");
    let text = row_string(&buffer, row);
    // find() returns a BYTE offset; box-drawing characters are multi-byte,
    // so convert to a character index before addressing buffer cells.
    let start = text.find("q: quit").unwrap();
    let key_x = text[..start].chars().count() as u16;

    assert_eq!(
        buffer.cell((key_x, row)).unwrap().fg,
        PRIMARY,
        "the keybinding key ('q') must render in the configured primary colour"
    );
    assert_eq!(
        buffer.cell((key_x + 3, row)).unwrap().fg,
        SECONDARY,
        "the keybinding description ('quit') must render in the configured secondary colour"
    );
}

#[test]
fn test_footer_with_default_colors_renders_keys_primary_and_descriptions_secondary() {
    let app = App::test_default();
    let buffer = render_footer(&app);

    let row = (0..buffer.area.height)
        .find(|y| row_string(&buffer, *y).contains("q: quit"))
        .expect("footer row with the quit keybinding");
    let text = row_string(&buffer, row);
    let start = text.find("q: quit").unwrap();
    let key_x = text[..start].chars().count() as u16;

    assert_eq!(
        buffer.cell((key_x, row)).unwrap().fg,
        ratatui::style::Color::White,
        "default primary text is terminal white"
    );
    assert_eq!(
        buffer.cell((key_x + 3, row)).unwrap().fg,
        ratatui::style::Color::DarkGray,
        "default secondary text is terminal dark gray"
    );
}

#[test]
fn test_input_popup_border_keeps_the_built_in_style_when_text_colors_are_configured() {
    let text_styles = kanban_tui::theme::text_styles(&kanban_core::AppConfig {
        primary_text_color: Some("#FF00FF".to_string()),
        ..Default::default()
    });

    // Tall enough that the 30%-height popup keeps its margin and the input
    // box (Length(3)) actually renders inside it.
    let backend = TestBackend::new(60, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            kanban_tui::components::popup::render_input_popup(
                frame,
                "Create New Project",
                "Project Name:",
                "typed text",
                0,
                text_styles,
                kanban_tui::theme::default_accent_styles().focused,
            );
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();

    // The popup has two borders: the outer block (unstyled fg, unchanged)
    // and the input box, whose border must keep the built-in white instead
    // of the configured primary. No border cell may carry the configured
    // colour; the input box's border must be visibly pinned.
    let mut border_cells = 0;
    let mut white_borders = 0;
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            let cell = buffer.cell((x, y)).unwrap();
            if ["┌", "┐", "└", "┘", "─", "│"].contains(&cell.symbol()) {
                border_cells += 1;
                assert_ne!(
                    cell.fg, PRIMARY,
                    "input popup border cell ({x},{y}) must not take the configured primary colour"
                );
                if cell.fg == ratatui::style::Color::White {
                    white_borders += 1;
                }
            }
        }
    }
    assert!(border_cells > 0, "expected the popup to render a border");
    assert!(
        white_borders > 0,
        "expected the input box's border to keep the built-in white"
    );
}

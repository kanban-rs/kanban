use kanban_tui::app::mode::{AppMode, DialogMode};
use kanban_tui::components::centered_rect;
use kanban_tui::App;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

const WIDTH: u16 = 120;
const HEIGHT: u16 = 30;

fn render_app(app: &mut App) -> Buffer {
    let backend = TestBackend::new(WIDTH, HEIGHT);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            kanban_tui::ui::render(app, frame);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn left_border_fg(buffer: &Buffer, popup: Rect) -> Option<Color> {
    buffer
        .cell((popup.x, popup.y + 1))
        .map(|cell| cell.style().fg)
        .unwrap()
}

#[test]
fn test_input_popup_outer_border_uses_the_focused_accent() {
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::CreateBoard));

    let buffer = render_app(&mut app);
    let popup = centered_rect(60, 30, Rect::new(0, 0, WIDTH, HEIGHT));

    assert_eq!(
        left_border_fg(&buffer, popup),
        app.accent_styles().focused.fg,
        "the create-project input popup must draw its outer border in the focused accent"
    );
}

#[test]
fn test_relationship_popup_outer_border_uses_the_focused_accent() {
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));

    let buffer = render_app(&mut app);
    let popup = centered_rect(60, 70, Rect::new(0, 0, WIDTH, HEIGHT));

    assert_eq!(
        left_border_fg(&buffer, popup),
        app.accent_styles().focused.fg,
        "the set-parents popup must draw its outer border in the focused accent"
    );
}

#[test]
fn test_confirm_popup_outer_border_uses_the_focused_accent() {
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::DeletePermanentBoardConfirm));

    let buffer = render_app(&mut app);
    let popup = centered_rect(60, 40, Rect::new(0, 0, WIDTH, HEIGHT));

    assert_eq!(
        left_border_fg(&buffer, popup),
        app.accent_styles().focused.fg,
        "the permanent-delete confirm popup must draw its outer border in the focused accent"
    );
}

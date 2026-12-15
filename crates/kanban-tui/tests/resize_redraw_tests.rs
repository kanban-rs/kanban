use kanban_tui::app::size_changed;
use kanban_tui::ui::render;
use kanban_tui::App;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;

#[test]
fn test_render_records_frame_area_in_non_help_mode() {
    let mut app = App::test_default();
    assert_eq!(app.view.last_frame_area, Rect::default());
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| render(&mut app, frame)).unwrap();
    assert_eq!(
        app.view.last_frame_area,
        Rect::new(0, 0, 100, 30),
        "render must track the frame area in every mode so the resize fallback can compare against the real last frame"
    );
}

#[test]
fn test_render_updates_recorded_frame_area_after_resize() {
    let mut app = App::test_default();
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| render(&mut app, frame)).unwrap();
    terminal.backend_mut().resize(80, 24);
    terminal.draw(|frame| render(&mut app, frame)).unwrap();
    assert_eq!(
        app.view.last_frame_area,
        Rect::new(0, 0, 80, 24),
        "after a resize the recorded area must match the new geometry"
    );
    assert!(
        !size_changed(app.view.last_frame_area, (80, 24)),
        "the fallback must settle once a frame has been drawn at the new size"
    );
}

#[test]
fn test_handle_resize_sets_needs_redraw() {
    let mut app = App::test_default();
    app.needs_redraw = false;
    app.handle_resize();
    assert!(
        app.needs_redraw,
        "handle_resize must flag the frame for a redraw"
    );
}

#[test]
fn test_handle_resize_does_not_touch_other_state() {
    let mut app = App::test_default();
    let before = app.view.last_frame_area;
    app.needs_redraw = false;
    app.handle_resize();
    assert!(app.needs_redraw);
    assert_eq!(
        app.view.last_frame_area, before,
        "handle_resize must not modify the last frame area"
    );
}

#[test]
fn test_size_changed_when_dimensions_match_returns_false() {
    let last = Rect::new(0, 0, 100, 30);
    assert!(!size_changed(last, (100, 30)));
}

#[test]
fn test_size_changed_when_width_differs_returns_true() {
    let last = Rect::new(0, 0, 100, 30);
    assert!(size_changed(last, (80, 30)));
}

#[test]
fn test_size_changed_when_height_differs_returns_true() {
    let last = Rect::new(0, 0, 100, 30);
    assert!(size_changed(last, (100, 24)));
}

#[test]
fn test_size_changed_when_origin_differs_but_size_matches_returns_false() {
    let last = Rect::new(5, 5, 100, 30);
    assert!(
        !size_changed(last, (100, 30)),
        "only width/height matter, not the rect origin"
    );
}

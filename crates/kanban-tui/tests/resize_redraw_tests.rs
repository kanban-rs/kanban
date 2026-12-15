use kanban_tui::app::size_changed;
use kanban_tui::App;
use ratatui::layout::Rect;

#[test]
fn test_handle_resize_sets_needs_redraw() {
    let mut app = App::test_default();
    app.needs_redraw = false;
    app.handle_resize(100, 30);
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
    app.handle_resize(120, 40);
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

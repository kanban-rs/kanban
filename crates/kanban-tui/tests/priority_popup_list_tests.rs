mod helpers;

use kanban_tui::app::mode::{AppMode, DialogMode};
use kanban_tui::components::{BulkPriorityDialog, PriorityDialog, SelectionDialog};
use kanban_tui::App;

#[test]
fn test_priority_dialog_keeps_selected_row_visible_and_shows_scroll_indicator() {
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::SetCardPriority));
    app.dialog_input.priority_selection.set(Some(3));

    let output = helpers::render_widget_to_string(80, 12, |frame| {
        PriorityDialog.render(&app, frame);
    });

    assert!(
        output.contains("above") || output.contains("below"),
        "a scroll indicator must appear when the priority list overflows the popup; output was:\n{output}"
    );
    assert!(
        output.contains("Critical"),
        "the selected row must stay visible after navigating past the fold; output was:\n{output}"
    );
}

#[test]
fn test_bulk_priority_dialog_keeps_selected_row_visible_and_shows_scroll_indicator() {
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::SetMultipleCardsPriority));
    app.dialog_input.priority_selection.set(Some(3));

    let output = helpers::render_widget_to_string(80, 12, |frame| {
        BulkPriorityDialog { count: 2 }.render(&app, frame);
    });

    assert!(
        output.contains("above") || output.contains("below"),
        "a scroll indicator must appear when the priority list overflows the popup; output was:\n{output}"
    );
    assert!(
        output.contains("Critical"),
        "the selected row must stay visible after navigating past the fold; output was:\n{output}"
    );
}

mod helpers;

use kanban_tui::app::mode::{AppMode, DialogMode};
use kanban_tui::App;

fn setup_app_with_filter_dialog() -> App {
    use kanban_domain::CardFilters;
    use kanban_view::filters::FilterDialogState;
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::FilterOptions));
    app.filter.dialog_state = Some(FilterDialogState::new(CardFilters::default()));
    app
}

#[test]
fn test_render_filter_options_popup_renders_without_dialog_state() {
    let app = App::test_default();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });
    // Without dialog state active, the outer popup block still renders with its title
    assert!(
        output.contains("Filter Options"),
        "Popup should render its title even without dialog state"
    );
}

#[test]
fn test_render_filter_options_popup_shows_sprints_section() {
    let app = setup_app_with_filter_dialog();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });
    assert!(output.contains("Sprints"));
}

#[test]
fn test_render_filter_options_popup_shows_date_range_section() {
    let app = setup_app_with_filter_dialog();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });
    assert!(output.contains("Date Range"));
}

#[test]
fn test_render_filter_options_popup_shows_labels_section() {
    let app = setup_app_with_filter_dialog();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });
    assert!(output.contains("Labels"));
    assert!(output.contains("(no labels in registry)"));
}

#[test]
fn test_render_filter_popup_with_sprint_shows_sprint_name() {
    use kanban_domain::CardFilters;
    use kanban_view::filters::FilterDialogState;
    let mut app = App::test_default();
    use kanban_domain::KanbanOperations;
    let board = app
        .ctx
        .create_board("Test Board".to_string(), None)
        .unwrap();
    app.ctx
        .create_sprint(board.id, None, Some("Sprint".to_string()))
        .unwrap();
    app.selection.active_board_id = app
        .ctx
        .data_store()
        .list_boards()
        .unwrap()
        .first()
        .map(|b| b.id);
    app.push_mode(AppMode::Dialog(DialogMode::FilterOptions));
    app.filter.dialog_state = Some(FilterDialogState::new(CardFilters::default()));
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });
    assert!(output.contains("Sprint 1") || output.contains("Sprint"));
    assert!(!output.contains("no sprints available"));
}

#[test]
fn test_filter_popup_orders_sprints_like_the_assign_dialog() {
    use kanban_domain::{CardFilters, KanbanOperations};
    use kanban_view::filters::FilterDialogState;
    let mut app = App::test_default();
    let board = app.ctx.create_board("B".to_string(), None).unwrap();
    let planning_1 = app.ctx.create_sprint(board.id, None, None).unwrap();
    let active_2 = app.ctx.create_sprint(board.id, None, None).unwrap();
    let completed_3 = app.ctx.create_sprint(board.id, None, None).unwrap();
    app.ctx.activate_sprint(active_2.id, Some(7)).unwrap();
    app.ctx.activate_sprint(completed_3.id, Some(7)).unwrap();
    app.ctx.complete_sprint(completed_3.id).unwrap();
    app.selection.active_board_id = Some(board.id);
    app.reload_model();
    app.prepare_frame();
    app.push_mode(AppMode::Dialog(DialogMode::FilterOptions));
    app.filter.dialog_state = Some(FilterDialogState::new(CardFilters::default()));

    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_filter_options_popup(&app, frame);
    });

    let name = |s: &kanban_domain::Sprint| s.formatted_name(&board, None);
    let (n1, n2, n3) = (name(&planning_1), name(&active_2), name(&completed_3));
    let pos = |s: &str| {
        output
            .find(s)
            .unwrap_or_else(|| panic!("{s} must render in the filter popup:\n{output}"))
    };

    assert!(
        pos(&n2) < pos(&n1),
        "the active sprint (#2) must render before the planning sprint (#1), \
         mirroring the assign dialog's number-desc order"
    );
    assert!(
        pos(&n1) < pos(&n3),
        "the Active/Planning section must render before the completed sprint (#3)"
    );
}

#[test]
fn test_filter_dialog_space_toggles_the_sprint_shown_on_the_row() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CardFilters, KanbanOperations};
    use kanban_view::filters::FilterDialogState;
    let mut app = App::test_default();
    let board = app.ctx.create_board("B".to_string(), None).unwrap();
    let planning_1 = app.ctx.create_sprint(board.id, None, None).unwrap();
    let active_2 = app.ctx.create_sprint(board.id, None, None).unwrap();
    app.ctx.activate_sprint(active_2.id, Some(7)).unwrap();
    app.selection.active_board_id = Some(board.id);
    app.reload_model();
    app.prepare_frame();
    app.push_mode(AppMode::Dialog(DialogMode::FilterOptions));
    app.filter.dialog_state = Some(FilterDialogState::new(CardFilters::default()));

    // Row 0 is the unassigned toggle; the first Down lands on the first
    // sprint row, which in assign-dialog order is the active sprint (#2).
    app.handle_filter_options_popup(KeyCode::Char('j'));
    app.handle_filter_options_popup(KeyCode::Char(' '));

    let state = app
        .filter
        .dialog_state
        .as_ref()
        .expect("dialog stays open on toggle");
    assert!(
        state.filters.selected_sprint_ids.contains(&active_2.id),
        "Space on the first sprint row must toggle the sprint shown there \
         (active #2 in assign order), got {:?}",
        state.filters.selected_sprint_ids
    );
    assert!(
        !state.filters.selected_sprint_ids.contains(&planning_1.id),
        "Space must not toggle the raw-order-first sprint (#1)"
    );
}

#[test]
fn test_label_filter_excludes_non_matching_cards() {
    use kanban_domain::{CreateCardOptions, KanbanOperations};

    let mut app = App::test_default();
    let board = app.ctx.create_board("Board".to_string(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();
    let card_bug = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Bug card".to_string(),
            CreateCardOptions {
                labels: Some(vec!["bug".to_string()]),
                ..Default::default()
            },
        )
        .unwrap();
    let card_feature = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Feature card".to_string(),
            CreateCardOptions {
                labels: Some(vec!["feature".to_string()]),
                ..Default::default()
            },
        )
        .unwrap();

    app.selection.active_board_id = Some(board.id);
    app.reload_model();

    // Without an active label filter both cards are visible.
    app.prepare_frame();
    let all = app
        .view
        .strategy
        .get_active_task_list()
        .map(|l| l.cards.clone())
        .unwrap_or_default();
    assert!(
        all.contains(&card_bug.id) && all.contains(&card_feature.id),
        "no label filter: both cards must be visible"
    );

    // Setting the label filter to "bug" hides the "feature" card.
    app.filter.active_labels = Some(vec!["bug".to_string()]);
    app.prepare_frame();
    let filtered = app
        .view
        .strategy
        .get_active_task_list()
        .map(|l| l.cards.clone())
        .unwrap_or_default();
    assert_eq!(filtered.len(), 1, "label filter should show exactly 1 card");
    assert!(
        filtered.contains(&card_bug.id),
        "card with the 'bug' label must be visible"
    );
    assert!(
        !filtered.contains(&card_feature.id),
        "card without the 'bug' label must be hidden"
    );

    // Clearing the label filter restores both cards.
    app.filter.active_labels = None;
    app.prepare_frame();
    let restored = app
        .view
        .strategy
        .get_active_task_list()
        .map(|l| l.cards.clone())
        .unwrap_or_default();
    assert!(
        restored.contains(&card_bug.id) && restored.contains(&card_feature.id),
        "clearing the label filter shows all cards again"
    );
}

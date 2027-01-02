mod helpers;

use kanban_tui::App;

#[test]
fn test_render_manage_parents_popup_renders_without_panic() {
    let mut app = App::test_default();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(output.contains("Set Parents"));
}

#[test]
fn test_render_manage_children_popup_renders_without_panic() {
    let mut app = App::test_default();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_children_popup(&mut app, frame);
    });
    assert!(output.contains("Set Children"));
}

#[test]
fn test_render_manage_parents_popup_shows_search_box() {
    let mut app = App::test_default();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(output.contains("Search"));
}

#[test]
fn test_render_manage_parents_popup_shows_no_cards_when_empty() {
    let mut app = App::test_default();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(output.contains("No eligible"));
}

#[test]
fn test_render_manage_parents_popup_search_active_shows_query() {
    use kanban_tui::app::mode::{AppMode, DialogMode};
    let mut app = App::test_default();
    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.search_active = true;
    app.relationship.search = "test".to_string();
    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(output.contains("test"));
}

/// Cycle 5 of the KAN-504 refactor rewired the relationship popup to
/// drive edge mutations through `GraphOperations::set_parent` /
/// `remove_parent` rather than constructing `Command::Dependency`
/// directly. The existing render tests don't exercise the mutation
/// path, so without this test the new wiring is only checked at
/// compile time. Press Enter on the selected candidate and assert
/// the edge appears on the data store's graph.
#[test]
fn test_manage_parents_popup_enter_creates_parent_edge() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};

    let mut app = App::test_default();

    // Create a board with a column and two cards; the second is the
    // active card, the first is the candidate parent.
    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let parent = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Parent".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let child = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Child".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    // Wire the model so it reflects the data store.
    // `selection.active_card` points at child.
    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
    app.selection.active_card_id = Some(child.id);

    // Enter ManageParents mode with the parent as the only candidate
    // and select it.
    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = vec![parent.id];
    app.relationship.popup_list.update_item_count(1);

    app.handle_manage_parents_popup(KeyCode::Enter);

    let graph = app.ctx.data_store().get_graph().unwrap();
    let parents = graph.parents(child.id);
    assert!(
        parents.contains(&parent.id),
        "Enter on selected parent must add a parent->child edge; graph.parents(child) = {parents:?}, expected to contain {parent_id}",
        parent_id = parent.id
    );
    assert_eq!(
        graph.spawns_edges().len(),
        1,
        "exactly one parent-of edge should be present"
    );
}

/// When `attach_child` / `detach_child` fails in the popup (cycle,
/// self-reference, duplicate), the user must see an error banner.
/// Without this feedback the popup looks like a no-op: the selection
/// doesn't toggle, no banner appears, and the user has no way to know
/// the operation was rejected. The fix calls `set_error` on the failure
/// branch alongside the existing success-toggle path.
#[test]
fn test_manage_parents_popup_cycle_surfaces_error_banner_to_user() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, GraphOperations, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};

    let mut app = App::test_default();

    // Seed three cards in a chain a -> b -> c. Then in the popup we
    // try to make a a parent of c — that would close the cycle
    // a -> b -> c -> a and must fail.
    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let a = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "A".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let b = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "B".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let c = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "C".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    // a -> b
    app.ctx.attach_child(a.id, b.id).unwrap();
    // b -> c
    app.ctx.attach_child(b.id, c.id).unwrap();

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
    // active card is `a`; the popup will offer `c` as a candidate parent
    // and choosing it would close the cycle c -> a -> b -> c.
    app.selection.active_card_id = Some(a.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = vec![c.id];
    app.relationship.popup_list.update_item_count(1);

    // Sanity: no banner before the failed attempt.
    assert!(
        app.ui_state.banner.is_none(),
        "banner must start empty before the cycle attempt"
    );

    app.handle_manage_parents_popup(KeyCode::Enter);

    // The graph state must NOT have the cycle-creating edge.
    let graph = app.ctx.data_store().get_graph().unwrap();
    assert!(
        !graph.parents(a.id).contains(&c.id),
        "c->a edge would close the cycle and must be rejected"
    );

    // The user must see an error banner explaining the rejection.
    let banner = app
        .ui_state
        .banner
        .as_ref()
        .expect("failed attach_child must surface an error banner");
    let msg_lower = banner.message.to_lowercase();
    assert!(
        msg_lower.contains("cycle") || msg_lower.contains("error") || msg_lower.contains("fail"),
        "banner must explain the failure; got {:?}",
        banner.message
    );

    // The selection must not have been toggled (the relationship state
    // tracks the desired UI selection; a failed mutation must not flip it).
    assert!(
        !app.relationship.selected.contains(&c.id),
        "failed attach_child must not toggle the popup selection"
    );
}

#[test]
fn test_manage_popup_toggle_shows_linked_card_in_relationship_box() {
    use crossterm::event::KeyCode;

    let mut app = App::test_default();

    app.handle_create_board_key();
    app.input.set("Board".to_string());
    app.handle_create_board_dialog(KeyCode::Enter);
    app.handle_selection_activate();
    assert!(app.selection.active_board_id.is_some(), "board activated");

    for title in ["C", "P", "T"] {
        app.handle_create_card_key();
        app.input.set(title.to_string());
        app.handle_create_card_dialog(KeyCode::Enter);
    }

    for _ in 0..10 {
        let selected = app.get_selected_card_in_context().map(|c| c.title.clone());
        if selected.as_deref() == Some("T") {
            break;
        }
        app.handle_navigation_down();
    }
    let selected = app.get_selected_card_in_context().map(|c| c.title.clone());
    assert_eq!(selected.as_deref(), Some("T"), "navigated to card T");
    app.handle_selection_activate();

    app.handle_manage_parents();
    let idx = candidate_index_by_title(&app, "P");
    app.relationship.popup_list.jump_to(idx);
    app.handle_manage_parents_popup(KeyCode::Enter);
    app.handle_manage_parents_popup(KeyCode::Esc);

    app.handle_manage_children();
    let idx = candidate_index_by_title(&app, "C");
    app.relationship.popup_list.jump_to(idx);
    app.handle_manage_children_popup(KeyCode::Enter);
    app.handle_manage_children_popup(KeyCode::Esc);

    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::ui::render(&mut app, frame);
    });

    assert!(
        output.contains("→ P"),
        "P must appear as a row in the Parents box after the toggle; box output was:\n{output}"
    );
    assert!(
        output.contains("→ C"),
        "C must appear as a row in the Children box after the toggle; box output was:\n{output}"
    );
}

#[test]
fn test_manage_popup_detach_removes_row_from_relationship_box() {
    use crossterm::event::KeyCode;

    let mut app = App::test_default();

    app.handle_create_board_key();
    app.input.set("Board".to_string());
    app.handle_create_board_dialog(KeyCode::Enter);
    app.handle_selection_activate();

    for title in ["C", "P", "T"] {
        app.handle_create_card_key();
        app.input.set(title.to_string());
        app.handle_create_card_dialog(KeyCode::Enter);
    }

    for _ in 0..10 {
        let selected = app.get_selected_card_in_context().map(|c| c.title.clone());
        if selected.as_deref() == Some("T") {
            break;
        }
        app.handle_navigation_down();
    }
    app.handle_selection_activate();

    app.handle_manage_parents();
    let idx = candidate_index_by_title(&app, "P");
    app.relationship.popup_list.jump_to(idx);
    app.handle_manage_parents_popup(KeyCode::Enter);
    app.handle_manage_parents_popup(KeyCode::Esc);

    let attached = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::ui::render(&mut app, frame);
    });
    assert!(
        attached.contains("→ P"),
        "P must appear after attach; output was:\n{attached}"
    );

    app.handle_manage_parents();
    let idx = candidate_index_by_title(&app, "P");
    app.relationship.popup_list.jump_to(idx);
    app.handle_manage_parents_popup(KeyCode::Enter);
    app.handle_manage_parents_popup(KeyCode::Esc);

    let detached = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::ui::render(&mut app, frame);
    });
    assert!(
        !detached.contains("→ P"),
        "P must be gone from the Parents box after detach; output was:\n{detached}"
    );
}

fn first_cell_style_for(buffer: &ratatui::buffer::Buffer, needle: &str) -> ratatui::style::Style {
    for y in 0..buffer.area.height {
        let mut row = String::new();
        for x in 0..buffer.area.width {
            row.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
        }
        if let Some(byte_idx) = row.find(needle) {
            let x = row[..byte_idx].chars().count() as u16;
            return buffer.cell((x, y)).expect("cell exists").style();
        }
    }
    panic!("text {needle:?} not found in buffer");
}

#[test]
fn test_manage_parents_popup_renders_indicators_and_hint_in_a_reliably_visible_color() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    use ratatui::Terminal;

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let active = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Active".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let mut candidate_ids = Vec::new();
    for i in 0..30 {
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                format!("Card-{i:02}"),
                CreateCardOptions::default(),
            )
            .unwrap();
        candidate_ids.push(card.id);
    }

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
    app.selection.active_card_id = Some(active.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = candidate_ids;

    for _ in 0..25 {
        app.handle_manage_parents_popup(KeyCode::Char('j'));
    }

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            kanban_tui::components::render_manage_parents_popup(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();

    let indicator_style = first_cell_style_for(&buffer, "cards below");
    let hint_style = first_cell_style_for(&buffer, "j/k: navigate");

    assert_eq!(
        indicator_style.fg,
        Some(Color::Gray),
        "the below-indicator must render in a color every palette shows on the black popup background"
    );
    assert_eq!(
        hint_style.fg,
        Some(Color::Gray),
        "the hint line must render in a color every palette shows on the black popup background"
    );
}

#[test]
fn test_manage_parents_popup_pages_long_candidate_list_and_keeps_selection_visible() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let active = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Active".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let mut candidate_ids = Vec::new();
    for i in 0..30 {
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                format!("Card-{i:02}"),
                CreateCardOptions::default(),
            )
            .unwrap();
        candidate_ids.push(card.id);
    }

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
    app.selection.active_card_id = Some(active.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = candidate_ids;

    for _ in 0..25 {
        app.handle_manage_parents_popup(KeyCode::Char('j'));
    }

    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });

    assert!(
        output.contains("Card-25"),
        "the selected row (index 25 of 30) must be visible in the popup buffer after navigating deep; output was:\n{output}"
    );
    assert!(
        !output.contains("Card-00"),
        "rows scrolled above the viewport must not be rendered; output was:\n{output}"
    );
    assert!(
        output.contains("above"),
        "a scroll indicator must appear when content exists above the viewport; output was:\n{output}"
    );
    assert!(
        output.contains("below"),
        "a scroll indicator must appear when content exists below the viewport; output was:\n{output}"
    );
}

#[test]
fn test_manage_parents_popup_toggle_after_search_targets_the_filtered_card() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};
    use std::collections::HashSet;

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let active = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Active".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let bravo = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Bravo".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let alpha = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Alpha".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let charlie = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Charlie".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
    app.selection.active_card_id = Some(active.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = vec![bravo.id, alpha.id, charlie.id];
    app.relationship.popup_list.update_item_count(3);

    app.relationship.search_active = true;
    app.handle_manage_parents_popup(KeyCode::Char('a'));
    assert_eq!(
        app.relationship.popup_list.get_selected_index(),
        Some(0),
        "filtering must reset the selection to the first filtered card"
    );

    app.handle_manage_parents_popup(KeyCode::Enter);
    app.handle_manage_parents_popup(KeyCode::Char('j'));
    assert_eq!(
        app.relationship.popup_list.get_selected_index(),
        Some(1),
        "j must move within the filtered list"
    );

    app.handle_manage_parents_popup(KeyCode::Enter);

    let graph = app.ctx.data_store().get_graph().unwrap();
    let parents: HashSet<_> = graph.parents(active.id).into_iter().collect();
    assert!(
        parents.contains(&alpha.id),
        "toggle-after-search must target the filtered card at the selected index (Alpha), got {parents:?}"
    );
    assert!(
        !parents.contains(&bravo.id),
        "toggle-after-search must not target the pre-filter index (Bravo)"
    );
}

#[test]
fn test_manage_parents_popup_search_change_resyncs_the_popup_list_count() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};
    use kanban_tui::app::mode::{AppMode, DialogMode};

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let mut ids = Vec::new();
    for title in ["Alpha", "Bravo", "Charlie"] {
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                title.into(),
                CreateCardOptions::default(),
            )
            .unwrap();
        ids.push(card.id);
    }

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = ids;
    app.relationship.popup_list.update_item_count(3);

    app.relationship.search_active = true;
    app.handle_manage_parents_popup(KeyCode::Char('b'));
    assert_eq!(
        app.relationship.popup_list.len(),
        1,
        "the popup list count must follow the filtered set, not the stale candidate count"
    );

    let narrowed = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(narrowed.contains("Bravo"), "filtered view must show Bravo");
    assert!(
        !narrowed.contains("Alpha") && !narrowed.contains("Charlie"),
        "filtered view must hide non-matching cards; output was:\n{narrowed}"
    );

    app.handle_manage_parents_popup(KeyCode::Backspace);
    assert_eq!(
        app.relationship.popup_list.len(),
        3,
        "relaxing the filter must re-sync the count back to the full filtered set"
    );
    assert_eq!(
        app.relationship.popup_list.get_selected_index(),
        Some(0),
        "every filter change must reset the selection"
    );
}

#[test]
fn test_manage_parents_popup_space_toggles_the_checkbox_and_renders_it() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations};
    use kanban_tui::app::mode::{AppMode, DialogMode};

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let active = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Active".into(),
            CreateCardOptions::default(),
        )
        .unwrap();
    let parent = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Parent".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    refresh_snapshot(&mut app);
    app.selection.active_card_id = Some(active.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = vec![parent.id];
    app.relationship.popup_list.update_item_count(1);

    app.handle_manage_parents_popup(KeyCode::Char(' '));
    refresh_snapshot(&mut app);
    let checked = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(
        checked.contains("[✓] Parent"),
        "Space must toggle the checkbox on; output was:\n{checked}"
    );

    app.handle_manage_parents_popup(KeyCode::Char(' '));
    refresh_snapshot(&mut app);
    let unchecked = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });
    assert!(
        unchecked.contains("[ ] Parent"),
        "Space must toggle the checkbox back off; output was:\n{unchecked}"
    );
}

fn refresh_snapshot(app: &mut App) {
    let snapshot = kanban_domain::Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);
}

#[test]
fn test_manage_parents_popup_k_navigation_does_not_banner_when_the_cards_tier_is_not_loaded() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Alpha".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);

    app.relationship.card_ids = vec![card.id, uuid::Uuid::new_v4()];
    app.relationship.popup_list.update_item_count(2);
    app.relationship.popup_list.jump_to(1);
    app.relationship.search = "a".to_string();

    app.handle_manage_parents_popup(KeyCode::Char('k'));

    assert!(
        app.ui_state.banner.is_none(),
        "k navigation must not banner on an unloaded cards tier; banner was: {:?}",
        app.ui_state.banner.as_ref().map(|b| &b.message)
    );
    assert_eq!(
        app.relationship.popup_list.get_selected_index(),
        Some(0),
        "k must still move the selection within the last synced count"
    );
}

#[test]
fn test_manage_parents_popup_render_does_not_reselect_after_the_selection_was_cleared() {
    use kanban_domain::{CreateCardOptions, KanbanOperations, Snapshot};

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Alpha".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let snapshot = Snapshot {
        archived_boards: Vec::new(),
        boards: app.ctx.data_store().list_boards().unwrap(),
        columns: app.ctx.data_store().list_all_columns().unwrap(),
        cards: app.ctx.data_store().list_all_cards().unwrap(),
        archived_cards: app.ctx.data_store().list_archived_cards().unwrap(),
        sprints: app.ctx.data_store().list_all_sprints().unwrap(),
        labels: app.ctx.data_store().list_labels().unwrap(),
        graph: app.ctx.data_store().get_graph().unwrap(),
        prefixes: Vec::new(),
    };
    app.load_snapshot(snapshot);

    app.relationship.card_ids = vec![card.id];
    app.relationship.popup_list.update_item_count(1);
    app.relationship.popup_list.selection.clear();

    let _ = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });

    assert!(
        app.relationship.popup_list.get_selected_index().is_none(),
        "rendering must not resurrect a selection that a declined search recompute cleared"
    );
}

#[test]
fn test_manage_parents_popup_shows_no_eligible_message_when_all_candidates_are_unresolvable() {
    let mut app = App::test_default();
    app.relationship.card_ids = vec![uuid::Uuid::new_v4()];

    let output = helpers::render_widget_to_string(120, 40, |frame| {
        kanban_tui::components::render_manage_parents_popup(&mut app, frame);
    });

    assert!(
        output.contains("No eligible"),
        "a non-empty candidate list whose cards cannot be resolved must fall back to the no-eligible message; output was:\n{output}"
    );
}

fn candidate_index_by_title(app: &App, title: &str) -> usize {
    app.relationship
        .card_ids
        .iter()
        .position(|id| {
            app.model
                .card_by_id_state(*id)
                .loaded()
                .map(|c| c.title == title)
                .unwrap_or(false)
        })
        .unwrap_or_else(|| panic!("candidate card {title:?} missing from popup list"))
}

#[test]
fn test_manage_parents_popup_highlights_the_selected_row_and_shows_the_full_hint_line() {
    use crossterm::event::KeyCode;
    use kanban_domain::{CreateCardOptions, KanbanOperations};
    use kanban_tui::app::mode::{AppMode, DialogMode};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    let mut app = App::test_default();

    let board = app.ctx.create_board("Board".into(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "TODO".into(), None)
        .unwrap();
    let active = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Active".into(),
            CreateCardOptions::default(),
        )
        .unwrap();

    let mut candidate_ids = Vec::new();
    for i in 0..30 {
        let card = app
            .ctx
            .create_card(
                board.id,
                column.id,
                format!("Card-{i:02}"),
                CreateCardOptions::default(),
            )
            .unwrap();
        candidate_ids.push(card.id);
    }

    refresh_snapshot(&mut app);
    app.selection.active_card_id = Some(active.id);

    app.push_mode(AppMode::Dialog(DialogMode::ManageParents));
    app.relationship.card_ids = candidate_ids;

    for _ in 0..25 {
        app.handle_manage_parents_popup(KeyCode::Char('j'));
    }

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            kanban_tui::components::render_manage_parents_popup(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();

    let mut text = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            text.push_str(buffer.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "));
        }
        text.push('\n');
    }

    assert_eq!(
        app.relationship.popup_list.get_selected_index(),
        Some(25),
        "25 navigate-down presses from the start must leave index 25 selected; output was:\n{text}"
    );

    assert!(
        text.contains("j/k: navigate | Space: toggle | /: search | Esc: close"),
        "the full hint line must render verbatim; output was:\n{text}"
    );

    assert_eq!(
        first_cell_style_for(&buffer, "Card-25").bg,
        Some(app.highlight_bg()),
        "the selected row must carry the highlight background; output was:\n{text}"
    );
}

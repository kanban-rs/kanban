mod helpers;

use helpers::CountingBackend;
use kanban_domain::{CreateCardOptions, KanbanOperations, LoadState};
use kanban_tui::app::mode::AppMode;
use kanban_tui::app::CardField;
use kanban_tui::components::build_description_lines;
use kanban_tui::App;

fn seed_card_with_description(
    app: &mut App,
    description: Option<&str>,
) -> (uuid::Uuid, uuid::Uuid) {
    let board = app.ctx.create_board("Test".to_string(), None).unwrap();
    let column = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Task".to_string(),
            CreateCardOptions {
                description: description.map(|d| d.to_string()),
                ..Default::default()
            },
        )
        .unwrap();
    (board.id, card.id)
}

#[test]
fn test_card_description_appears_in_detail_view() {
    let mut app = App::test_default();

    // Create board and column
    let board = app
        .ctx
        .create_board("Test Board".to_string(), None)
        .unwrap();
    let column = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();

    // Create card with description
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Test Task".to_string(),
            CreateCardOptions {
                description: Some("This is a test description".to_string()),
                ..Default::default()
            },
        )
        .unwrap();

    // Setup app state to show the card detail view
    app.selection.active_board_id = app
        .ctx
        .data_store()
        .list_boards()
        .unwrap()
        .first()
        .map(|b| b.id);
    app.selection.active_card_id = Some(card.id);

    // Verify the card has the description
    app.reload_model();
    app.prepare_frame();
    let cards = app.model.board_cards_state(board.id);
    let cards = cards.loaded().map(|v| v.as_slice()).unwrap_or(&[]);
    assert_eq!(cards.len(), 1);
    let displayed_card = &cards[0];

    println!("Card title: {}", displayed_card.title);
    println!("Card description: {:?}", displayed_card.description);

    assert_eq!(displayed_card.id, card.id);
    assert_eq!(displayed_card.title, "Test Task");
    assert_eq!(
        displayed_card.description,
        Some("This is a test description".to_string())
    );
}

#[test]
fn test_card_description_preserved_after_edit() {
    let mut app = App::test_default();

    // Create board and column
    let board = app
        .ctx
        .create_board("Test Board".to_string(), None)
        .unwrap();
    let column = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();

    // Create card with description
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Test Task".to_string(),
            CreateCardOptions {
                description: Some("Original description".to_string()),
                ..Default::default()
            },
        )
        .unwrap();

    // Verify description exists
    app.selection.active_board_id = Some(board.id);
    app.reload_model();
    app.prepare_frame();
    let cards_before = app.model.board_cards_state(board.id);
    let cards_before = cards_before.loaded().map(|v| v.as_slice()).unwrap_or(&[]);
    assert_eq!(
        cards_before[0].description,
        Some("Original description".to_string())
    );

    // Update the card's title
    use kanban_domain::CardUpdate;
    let updates = CardUpdate {
        title: Some("Updated Title".to_string()),
        ..Default::default()
    };
    let cmd = kanban_domain::commands::Command::Card(kanban_domain::commands::CardCommand::Update(
        kanban_domain::commands::UpdateCard {
            card_id: card.id,
            updates,
        },
    ));
    let _ = app.execute_command(cmd).unwrap();

    // Verify description is still there after update
    app.reload_model();
    app.prepare_frame();
    let cards_after = app.model.board_cards_state(board.id);
    let cards_after = cards_after.loaded().map(|v| v.as_slice()).unwrap_or(&[]);
    assert_eq!(cards_after.len(), 1);
    assert_eq!(cards_after[0].title, "Updated Title");
    assert_eq!(
        cards_after[0].description,
        Some("Original description".to_string()),
        "Description should be preserved after updating title"
    );
}

#[test]
fn test_markdown_rendering_of_description() {
    use kanban_domain::{Board, Card};
    use kanban_tui::components::*;

    let board = Board::new("Test Board", None::<String>);
    let column_id = uuid::Uuid::new_v4();

    // Test rendering of non-empty description
    let mut card = Card::new(board.id, column_id, "Test", 0);
    card.description = Some("# Heading\n\nSome **bold** text".to_string());

    let lines = build_description_lines(
        &card,
        kanban_tui::theme::text_styles(&kanban_core::AppConfig::default()),
    );
    println!("Description lines (non-empty): {:?}", lines);
    assert!(!lines.is_empty(), "Description should render some lines");

    // Test rendering of empty string
    card.description = Some("".to_string());
    let lines = build_description_lines(
        &card,
        kanban_tui::theme::text_styles(&kanban_core::AppConfig::default()),
    );
    println!("Description lines (empty string): {:?}", lines);
    assert!(
        !lines.is_empty(),
        "Empty string should still render 'No description' text"
    );
    assert_eq!(
        lines[0].to_string(),
        "No description",
        "Empty description should show placeholder text"
    );

    // Test rendering of None
    card.description = None;
    let lines = build_description_lines(
        &card,
        kanban_tui::theme::text_styles(&kanban_core::AppConfig::default()),
    );
    println!("Description lines (None): {:?}", lines);
    assert!(
        !lines.is_empty(),
        "None description should render 'No description' text"
    );
}

#[test]
fn test_card_with_empty_string_description_displays_placeholder() {
    let mut app = App::test_default();

    // Create board and column
    let board = app
        .ctx
        .create_board("Test Board".to_string(), None)
        .unwrap();
    let column = app
        .ctx
        .create_column(board.id, "Todo".to_string(), None)
        .unwrap();

    // Create card with empty string description (simulating user clearing a description)
    let card = app
        .ctx
        .create_card(
            board.id,
            column.id,
            "Test Task".to_string(),
            CreateCardOptions {
                description: Some("".to_string()), // Empty description
                ..Default::default()
            },
        )
        .unwrap();

    // Setup app state
    app.selection.active_board_id = app
        .ctx
        .data_store()
        .list_boards()
        .unwrap()
        .first()
        .map(|b| b.id);
    app.selection.active_card_id = Some(card.id);

    // Verify the card has an empty string description (not None)
    app.reload_model();
    app.prepare_frame();
    let cards = app.model.board_cards_state(board.id);
    let cards = cards.loaded().map(|v| v.as_slice()).unwrap_or(&[]);
    assert_eq!(cards[0].description, Some("".to_string()));

    // Verify rendering shows placeholder text instead of blank
    let lines = build_description_lines(
        cards[0],
        kanban_tui::theme::text_styles(&kanban_core::AppConfig::default()),
    );
    assert!(
        !lines.is_empty(),
        "Empty string description should show 'No description' placeholder"
    );
    assert_eq!(lines[0].to_string(), "No description");
}

#[test]
fn test_editing_the_description_of_a_list_loaded_card_opens_the_stores_description() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));

    let (backend, _reads, ops) = CountingBackend::wrap_summary_lists(app.ctx.backend());
    app.ctx.replace_backend(backend);
    app.selection.active_board_id = Some(board);
    app.reload_model();
    ops.lock().unwrap().clear();

    let list_copy_desc = app
        .model
        .card_by_id_state(card)
        .loaded()
        .map(|c| c.description.clone());
    assert_eq!(
        list_copy_desc,
        Some(None),
        "the list copy is loaded and the summary wrapper strips its description"
    );
    assert!(
        matches!(app.model.card_id_status(card), LoadState::NotLoaded),
        "the per-id tier has not been read yet"
    );

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert_eq!(
        opened,
        vec!["real body".to_string()],
        "the editor opens with the per-id description, not the list copy"
    );
    let get_card_reads = ops
        .lock()
        .unwrap()
        .iter()
        .filter(|op| op.method == "get_card")
        .count();
    assert_eq!(get_card_reads, 1, "exactly one per-id read");
}

#[test]
fn test_editing_the_description_does_not_open_when_the_per_id_read_fails() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));

    let backend = CountingBackend::wrap_summary_lists_failing(app.ctx.backend(), &["get_card"]);
    app.ctx.replace_backend(backend);
    app.selection.active_board_id = Some(board);
    app.reload_model();

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert!(
        opened.is_empty(),
        "the editor must not open when the per-id read fails"
    );
    let banner = app
        .ui_state
        .banner
        .as_ref()
        .expect("an error banner is shown");
    assert!(
        banner
            .message
            .contains("Can't load this card's description"),
        "the banner names the failed load and that the editor stayed closed, got: {}",
        banner.message
    );
}

#[test]
fn test_editing_the_description_twice_reads_the_per_id_card_once() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));

    let (backend, _reads, ops) = CountingBackend::wrap_summary_lists(app.ctx.backend());
    app.ctx.replace_backend(backend);
    app.selection.active_board_id = Some(board);
    app.reload_model();
    ops.lock().unwrap().clear();

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert_eq!(
        opened,
        vec!["real body".to_string(), "real body".to_string()],
        "both opens carry the description"
    );
    let get_card_reads = ops
        .lock()
        .unwrap()
        .iter()
        .filter(|op| op.method == "get_card")
        .count();
    assert_eq!(
        get_card_reads, 1,
        "the second open reuses the per-id copy; only one get_card"
    );
}

#[test]
fn test_editing_the_description_on_a_local_backend_opens_the_description() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));
    app.selection.active_board_id = Some(board);
    app.reload_model();

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert_eq!(opened, vec!["real body".to_string()]);
}

#[test]
fn test_editing_the_description_of_a_card_without_one_opens_empty() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, None);
    app.selection.active_board_id = Some(board);
    app.reload_model();

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Description, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert_eq!(
        opened,
        vec!["".to_string()],
        "a card with no description still opens an empty editor"
    );
}

#[test]
fn test_editing_the_title_of_a_list_loaded_card_reads_no_per_id_card() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));

    let (backend, _reads, ops) = CountingBackend::wrap_summary_lists(app.ctx.backend());
    app.ctx.replace_backend(backend);
    app.selection.active_board_id = Some(board);
    app.reload_model();
    ops.lock().unwrap().clear();

    app.selection.active_card_id = Some(card);
    let mut opened: Vec<String> = Vec::new();
    app.edit_card_field_with(CardField::Title, |_, seed| {
        opened.push(seed.to_string());
        Ok(None)
    })
    .unwrap();

    assert_eq!(
        opened,
        vec!["Task".to_string()],
        "the title comes from the list copy"
    );
    let get_card_reads = ops
        .lock()
        .unwrap()
        .iter()
        .filter(|op| op.method == "get_card")
        .count();
    assert_eq!(get_card_reads, 0, "the title arm reads no per-id card");
}

#[test]
fn test_card_detail_renders_the_stores_description_when_lists_carry_none() {
    let mut app = App::test_default();
    let (board, card) = seed_card_with_description(&mut app, Some("real body"));

    let (backend, _reads, _ops) = CountingBackend::wrap_summary_lists(app.ctx.backend());
    app.ctx.replace_backend(backend);
    app.selection.active_board_id = Some(board);
    app.reload_model();

    app.selection.active_card_id = Some(card);
    app.mode = AppMode::CardDetail;
    app.refresh_view();
    app.prepare_frame();
    let rendered =
        helpers::render_widget_to_string(120, 30, |frame| kanban_tui::ui::render(&mut app, frame));

    assert!(
        rendered.contains("real body"),
        "the detail render must show the per-id description even when lists carry none"
    );
}

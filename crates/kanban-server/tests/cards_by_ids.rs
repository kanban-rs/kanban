#![cfg(feature = "test-helpers")]

//! `GET /v1/cards?ids=<uuid>,<uuid>,...` returns the full `CardResponse` of
//! every named id that exists, live or archived, in ascending id order. Ids
//! that do not exist are omitted; naming more than 100 ids is a 422.

use axum::http::StatusCode;
use kanban_core::KANBAN_VERSION;
use kanban_domain::{CreateCardOptions, KanbanOperations};
use kanban_server::state::AppState;
use kanban_server::test_helpers::{
    json_of, make_sqlite_state, make_state, send, send_with_headers,
};
use std::collections::HashMap;
use tempfile::tempdir;
use uuid::Uuid;

struct Board {
    id: Uuid,
    column: Uuid,
}

async fn seed_board(state: &AppState) -> Board {
    let mut ctx = state.ctx.lock().await;
    let board = ctx.create_board("Board".to_string(), None).unwrap();
    let column = ctx
        .create_column(board.id, "To Do".to_string(), None)
        .unwrap();
    Board {
        id: board.id,
        column: column.id,
    }
}

async fn seed_card(state: &AppState, board: &Board, description: &str) -> Uuid {
    let mut ctx = state.ctx.lock().await;
    ctx.create_card(
        board.id,
        board.column,
        "Task".to_string(),
        CreateCardOptions {
            description: Some(description.to_string()),
            ..Default::default()
        },
    )
    .unwrap()
    .id
}

fn ids_param(ids: &[Uuid]) -> String {
    ids.iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

async fn check_order_and_descriptions(state: &AppState) {
    let b1 = seed_board(state).await;
    let b2 = seed_board(state).await;
    let a = seed_card(state, &b1, "desc-a").await;
    let b = seed_card(state, &b1, "desc-b").await;
    let c = seed_card(state, &b2, "desc-c").await;

    let mut sorted = [a, b, c];
    sorted.sort();
    let uri = format!("/v1/cards?ids={}", ids_param(&[c, a, b]));
    let response = send(state, "GET", &uri, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    let arr = body.as_array().expect("array body");
    assert_eq!(arr.len(), 3);
    let got: Vec<Uuid> = arr
        .iter()
        .map(|card| card["id"].as_str().unwrap().parse().unwrap())
        .collect();
    assert_eq!(got, sorted, "cards must come back sorted by id ascending");
    let descs: HashMap<String, String> = arr
        .iter()
        .map(|card| {
            (
                card["id"].as_str().unwrap().to_string(),
                card["description"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(descs[&a.to_string()], "desc-a");
    assert_eq!(descs[&b.to_string()], "desc-b");
    assert_eq!(descs[&c.to_string()], "desc-c");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_returns_every_existing_card_in_id_order() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    check_order_and_descriptions(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_returns_every_existing_card_in_id_order_over_a_sqlite_locator() {
    let dir = tempdir().unwrap();
    let state = make_sqlite_state(&dir.path().join("s.db")).await;
    check_order_and_descriptions(&state).await;
}

async fn check_archived_stamp(state: &AppState) {
    let board = seed_board(state).await;
    let live = seed_card(state, &board, "live").await;
    let archived = seed_card(state, &board, "archived").await;
    {
        let mut ctx = state.ctx.lock().await;
        ctx.archive_card(archived).unwrap();
    }
    let uri = format!("/v1/cards?ids={}", ids_param(&[archived, live]));
    let response = send(state, "GET", &uri, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    let arr = body.as_array().expect("array body");
    assert_eq!(arr.len(), 2);
    for card in arr {
        let id: Uuid = card["id"].as_str().unwrap().parse().unwrap();
        if id == archived {
            let at = card
                .get("archived_at")
                .expect("the archived card carries archived_at");
            assert!(!at.is_null(), "archived_at must be a timestamp, not null");
        } else {
            assert!(
                card.get("archived_at").is_none(),
                "a live card omits archived_at entirely"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_stamps_archived_at_on_an_archived_card() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    check_archived_stamp(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_stamps_archived_at_on_an_archived_card_over_a_sqlite_locator() {
    let dir = tempdir().unwrap();
    let state = make_sqlite_state(&dir.path().join("s.db")).await;
    check_archived_stamp(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_omits_unknown_ids() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let board = seed_board(&state).await;
    let real = seed_card(&state, &board, "real").await;
    let uri = format!("/v1/cards?ids={}", ids_param(&[real, Uuid::new_v4()]));
    let response = send(&state, "GET", &uri, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    let arr = body.as_array().expect("array body");
    assert_eq!(arr.len(), 1, "the unknown id is omitted, never a 404");
    assert_eq!(arr[0]["id"], real.to_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_without_ids_returns_an_empty_array() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let board = seed_board(&state).await;
    seed_card(&state, &board, "real").await;
    let response = send(&state, "GET", "/v1/cards", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    assert_eq!(body, serde_json::json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_rejects_more_than_100_ids() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let over: Vec<Uuid> = (0..101).map(|_| Uuid::new_v4()).collect();
    let uri = format!("/v1/cards?ids={}", ids_param(&over));
    let response = send(&state, "GET", &uri, None).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_of(response).await;
    assert_eq!(body["code"], "VALIDATION_FAILED");

    let at_cap: Vec<Uuid> = (0..100).map(|_| Uuid::new_v4()).collect();
    let uri = format!("/v1/cards?ids={}", ids_param(&at_cap));
    let response = send(&state, "GET", &uri, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    assert_eq!(
        body,
        serde_json::json!([]),
        "100 unknown ids are all omitted"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_with_a_malformed_id_returns_400() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let response = send(&state, "GET", "/v1/cards?ids=nope", None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_get_cards_by_ids_returns_descriptions_for_a_versioned_client() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let board = seed_board(&state).await;
    let card = seed_card(&state, &board, "the body").await;
    let uri = format!("/v1/cards?ids={card}");
    let response = send_with_headers(
        &state,
        "GET",
        &uri,
        None,
        &[("x-kanban-client-version", KANBAN_VERSION)],
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_of(response).await;
    let arr = body.as_array().expect("array body");
    assert_eq!(arr.len(), 1);
    assert_eq!(
        arr[0]["description"], "the body",
        "the route never gates descriptions on the client contract"
    );
}

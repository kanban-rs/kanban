//! List-page walking over HTTP: every page asks for `page_size=500`, and the
//! pages after the first are fetched concurrently.

use kanban_backend_http::HttpBackend;
use kanban_domain::DataStore;
use kanban_server::test_helpers::{StubReply, StubServer, TestServer};
use kanban_service::KanbanOperations;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use uuid::Uuid;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn test_a_list_walk_asks_for_page_size_500_on_every_page() {
    let (server, record) = TestServer::start_recording_requests(|ctx| {
        ctx.create_board("Alpha".to_string(), Some("ALP".to_string()))
            .unwrap();
        ctx.create_board("Beta".to_string(), Some("BET".to_string()))
            .unwrap();
    })
    .await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();

    let boards = blocking(move || backend.list_boards().unwrap()).await;
    assert_eq!(boards.len(), 2, "both boards come back in the single page");

    {
        let records = record.lock().unwrap();
        let board_lists: Vec<_> = records.iter().filter(|r| r.path == "/v1/boards").collect();
        assert_eq!(board_lists.len(), 1, "two boards fit in one page of 500");
        assert_eq!(
            board_lists[0].query_param("page_size").as_deref(),
            Some("500"),
            "the list walk must ask for the server's maximum page size"
        );
    }

    server.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_a_1001_card_column_is_read_in_three_pages() {
    let mut board_id = Uuid::nil();
    let mut column_id = Uuid::nil();
    let (server, record) = TestServer::start_recording_requests(|ctx| {
        let board = ctx
            .create_board("Alpha".to_string(), Some("ALP".to_string()))
            .unwrap();
        let column = ctx
            .create_column(board.id, "Col".to_string(), None)
            .unwrap();
        for i in 0..1001 {
            ctx.create_card(board.id, column.id, format!("Card {i}"), Default::default())
                .unwrap();
        }
        board_id = board.id;
        column_id = column.id;
    })
    .await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();
    let col = column_id;
    let board = board_id;

    let cards = blocking(move || backend.list_cards_by_column(col).unwrap()).await;

    let ids: std::collections::HashSet<Uuid> = cards.iter().map(|c| c.id).collect();
    assert_eq!(ids.len(), 1001, "every seeded card must come back");
    let positions: Vec<i32> = cards.iter().map(|c| c.position).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted, "cards must come back in position order");

    {
        let records = record.lock().unwrap();
        let wanted = format!("/v1/boards/{board}/cards");
        let page_requests: Vec<_> = records.iter().filter(|r| r.path == wanted).collect();
        assert_eq!(
            page_requests.len(),
            3,
            "1001 cards at page_size=500 is three pages, got {:?}",
            page_requests.iter().map(|r| &r.path).collect::<Vec<_>>()
        );
        let mut pages: Vec<String> = page_requests
            .iter()
            .filter_map(|r| r.query_param("page"))
            .collect();
        pages.sort();
        assert_eq!(
            pages,
            vec!["1".to_string(), "2".to_string(), "3".to_string()],
            "pages 1, 2 and 3 each exactly once"
        );
        for r in &page_requests {
            assert_eq!(
                r.query_param("page_size").as_deref(),
                Some("500"),
                "every page must ask for the maximum page size"
            );
        }
    }

    server.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
async fn test_a_list_walks_later_pages_concurrently() {
    let calls = AtomicUsize::new(0);
    let server = StubServer::start(move |_method, _path| {
        let n = calls.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            StubReply::json(
                200,
                r#"{"items":[],"total":2000,"page":1,"page_size":500,"total_pages":4}"#,
            )
        } else {
            std::thread::sleep(Duration::from_millis(300));
            StubReply::json(
                200,
                r#"{"items":[],"total":2000,"page":1,"page_size":500,"total_pages":4}"#,
            )
        }
    })
    .await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();

    let start = Instant::now();
    let boards = blocking(move || backend.list_boards().unwrap()).await;
    let elapsed = start.elapsed();

    assert!(boards.is_empty(), "every page is empty");
    assert_eq!(
        server.requests().len(),
        4,
        "page 1 plus the three later pages"
    );
    assert!(
        elapsed < Duration::from_millis(700),
        "later pages must overlap; took {elapsed:?}, a sequential walk needs at least 900ms"
    );

    server.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_a_walk_whose_later_page_fails_returns_the_error() {
    let calls = AtomicUsize::new(0);
    let server = StubServer::start(move |_method, _path| {
        let n = calls.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            StubReply::json(
                200,
                r#"{"items":[],"total":600,"page":1,"page_size":500,"total_pages":2}"#,
            )
        } else {
            StubReply::empty(503)
        }
    })
    .await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();

    let result = blocking(move || backend.list_boards()).await;

    assert!(
        result.is_err(),
        "a failing later page must not yield a partial Ok"
    );

    server.shutdown().await;
}

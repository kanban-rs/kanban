//! KAN-1739: every request `HttpBackend` sends carries
//! `x-kanban-client-version: <KANBAN_VERSION>` as a default header on its
//! `reqwest::Client` — the probe, every read and every write alike. The
//! server maps an absent header to the legacy contract, so the header must
//! be present on ALL requests, not just reads or just mutations.

use kanban_backend_http::HttpBackend;
use kanban_domain::KanbanOperations;
use kanban_server::test_helpers::TestServer;
use kanban_service::{AppConfig, KanbanContext};
use std::sync::Arc;

async fn ctx_over(server: &TestServer) -> KanbanContext {
    let backend = Arc::new(HttpBackend::new(&server.base_url()).unwrap());
    KanbanContext::open(backend, AppConfig::default())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn test_every_request_of_the_http_backend_carries_the_client_version_header() {
    let (server, record) = TestServer::start_recording_requests(|_| {}).await;
    let mut ctx = ctx_over(&server).await;

    let _boards = ctx.data_store().list_boards().unwrap();
    let _board = ctx.create_board("Roadmap".to_string(), None).unwrap();

    {
        let records = record.lock().unwrap();
        assert!(
            !records.is_empty(),
            "the probe, the read and the write must all have been recorded"
        );
        for r in records.iter() {
            assert_eq!(
                r.header(kanban_api::CLIENT_VERSION_HEADER),
                Some(kanban_core::KANBAN_VERSION),
                "{} {} is missing the client version header",
                r.method.as_str(),
                r.path
            );
        }
        assert!(
            records
                .iter()
                .any(|r| r.method.as_str() == "GET" && r.path == "/health"),
            "the open probe must be recorded"
        );
        assert!(
            records
                .iter()
                .any(|r| r.method.as_str() == "GET" && r.path == "/v1/boards"),
            "the list_boards read must be recorded"
        );
        assert!(
            records
                .iter()
                .any(|r| r.method.as_str() == "POST" && r.path == "/v1/boards"),
            "the create_board write must be recorded"
        );
    }

    server.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn test_reads_still_carry_no_client_id_header() {
    let (server, record) = TestServer::start_recording_requests(|_| {}).await;
    let ctx = ctx_over(&server).await;

    let _boards = ctx.data_store().list_boards().unwrap();

    {
        let records = record.lock().unwrap();
        let read = records
            .iter()
            .find(|r| r.method.as_str() == "GET" && r.path == "/v1/boards")
            .expect("the list_boards read must be recorded");
        assert!(
            read.header(kanban_api::CLIENT_ID_HEADER).is_none(),
            "the client id stays a per-mutation header; reads must not carry it"
        );
    }

    server.shutdown().await;
}

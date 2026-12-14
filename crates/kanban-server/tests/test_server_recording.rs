#![cfg(feature = "test-helpers")]

//! Wire-level recording tests for `TestServer::start_recording_requests`
//! (KAN-1738): a request's query string and headers must survive the router
//! layer so later cards can assert what the HTTP client actually sent
//! (`X-Kanban-Client-Version`, `page_size`, `ids=`, ...), not just how many
//! requests arrived. The existing `RequestLog`/`start_recording` pair keeps
//! its `(method, path)`-only behaviour, pinned by the guard test at the bottom.

use kanban_backend::KanbanBackend;
use kanban_persistence_json::{JsonDataStore, JsonFileStore};
use kanban_server::test_helpers::TestServer;
use std::sync::Arc;
use tempfile::tempdir;

#[tokio::test]
async fn test_start_recording_requests_keeps_the_query_string_and_headers_of_each_request() {
    let (server, record) = TestServer::start_recording_requests(|_| {}).await;

    let resp = server
        .client()
        .get(format!(
            "{}/v1/boards?page=2&page_size=500",
            server.base_url()
        ))
        .header("x-test-probe", "on")
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());

    let records = record.lock().unwrap();
    assert_eq!(records.len(), 1);
    let r = &records[0];
    assert_eq!(r.method.as_str(), "GET");
    assert_eq!(r.path, "/v1/boards");
    assert_eq!(r.query.as_deref(), Some("page=2&page_size=500"));
    assert_eq!(r.header("x-test-probe"), Some("on"));
    assert!(
        r.header("x-absent-probe").is_none(),
        "an absent header reads back as None"
    );
}

#[tokio::test]
async fn test_start_recording_requests_records_none_for_a_request_without_a_query() {
    let (server, record) = TestServer::start_recording_requests(|_| {}).await;

    let resp = server
        .client()
        .get(format!("{}/health", server.base_url()))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());

    let records = record.lock().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].query, None);
    assert!(records[0].query_pairs().is_empty());
}

#[tokio::test]
async fn test_recorded_request_query_param_percent_decodes_values() {
    let (server, record) = TestServer::start_recording_requests(|_| {}).await;

    let resp = server
        .client()
        .get(format!(
            "{}/v1/boards?ids=a%2Cb&page_size=500",
            server.base_url()
        ))
        .send()
        .await
        .unwrap();
    let _ = resp;

    let records = record.lock().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].query_param("ids").as_deref(),
        Some("a,b"),
        "query values are percent-decoded"
    );
    assert!(records[0].has_query_param("page_size", "500"));
    assert!(!records[0].has_query_param("page_size", "2"));
}

#[tokio::test]
async fn test_start_recording_requests_on_a_json_store_records_requests() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("board.json");
    let backend: Arc<dyn KanbanBackend> =
        Arc::new(JsonDataStore::new(Arc::new(JsonFileStore::new(&path))));
    let (server, record) = TestServer::start_recording_requests_on(backend, |_| {}).await;

    let resp = server
        .client()
        .get(format!("{}/v1/boards?page_size=500", server.base_url()))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());

    let records = record.lock().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].path, "/v1/boards");
    assert_eq!(records[0].query.as_deref(), Some("page_size=500"));
}

#[tokio::test]
async fn test_start_recording_still_records_method_and_path_only() {
    let (server, log) = TestServer::start_recording(|_| {}).await;

    let resp = server
        .client()
        .get(format!("{}/v1/boards?page=1", server.base_url()))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());

    let entries = log.lock().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0.as_str(), "GET");
    assert_eq!(entries[0].1, "/v1/boards");
}

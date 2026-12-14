#![cfg(feature = "test-helpers")]

//! KAN-1740: the client-contract middleware, extractor and resolver over a
//! real axum router. Unit tests on `parse` alone would pass with the
//! middleware never installed, so this drives an absent, a valid and a
//! malformed `X-Kanban-Client-Version` header through the layer and reads the
//! resolved behaviour back off a probe route.

use axum::body::{to_bytes, Body};
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware;
use axum::routing::get;
use axum::Router;
use kanban_core::KANBAN_VERSION;
use kanban_server::app;
use kanban_server::client_contract::{
    behaviour_for, resolve_client_contract, ClientContract, CLIENT_VERSION_HEADER,
};
use kanban_server::test_helpers::make_state;
use tempfile::tempdir;
use tower::ServiceExt;

fn behaviour_name(contract: ClientContract) -> String {
    format!("{:?}", behaviour_for(contract).card_list_descriptions)
}

fn probe_router(with_middleware: bool) -> Router {
    let app = Router::new().route(
        "/probe",
        get(|contract: ClientContract| async move { behaviour_name(contract) }),
    );
    if with_middleware {
        app.layer(middleware::from_fn(resolve_client_contract))
    } else {
        app
    }
}

async fn probe_body(router: Router, headers: &[(&str, &str)]) -> String {
    let mut builder = Request::builder().uri("/probe");
    for (k, v) in headers {
        builder = builder.header(*k, *v);
    }
    let res = router
        .oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

#[tokio::test]
async fn test_the_middleware_resolves_each_request_contract_through_a_real_router() {
    let router = probe_router(true);

    assert_eq!(
        probe_body(router.clone(), &[]).await,
        "Always",
        "an absent header is the legacy contract"
    );
    assert_eq!(
        probe_body(router.clone(), &[(CLIENT_VERSION_HEADER, KANBAN_VERSION)]).await,
        "OnRequest",
        "the running version understands the card-list description opt-in"
    );
    assert_eq!(
        probe_body(router, &[(CLIENT_VERSION_HEADER, "not-a-version")]).await,
        "Always",
        "a malformed header is treated exactly as absent"
    );
}

#[tokio::test]
async fn test_an_extractor_without_the_middleware_answers_legacy() {
    let router = probe_router(false);
    assert_eq!(
        probe_body(router, &[(CLIENT_VERSION_HEADER, KANBAN_VERSION)]).await,
        "Always",
        "a router built without the middleware answers Legacy, the safe default"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn test_router_with_serves_requests_carrying_a_malformed_version_header() {
    let dir = tempdir().unwrap();
    let state = make_state(&dir.path().join("s.json"));
    let router = app::router_with(state, Default::default());

    let req = Request::builder()
        .method("GET")
        .uri("/health")
        .header(CLIENT_VERSION_HEADER, "garbage")
        .body(Body::empty())
        .unwrap();
    let res = router.oneshot(req).await.unwrap();
    assert_eq!(
        res.status(),
        StatusCode::OK,
        "a malformed version header must never be rejected"
    );
}

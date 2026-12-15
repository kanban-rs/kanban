//! Shared test utilities for `kanban-server` integration tests.
//!
//! This module is shared across separate integration-test binaries; each binary only uses a
//! subset, so unused items here would otherwise warn as dead code per-binary.
#![allow(dead_code)]

mod stub_server;

pub use stub_server::{StubReply, StubServer, EMPTY_PAGE_BODY, PRE_HANDSHAKE_HEALTH_BODY};

use crate::app;
use crate::state::AppState;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use kanban_backend_memory::InMemoryStore;
use kanban_persistence_json::{JsonDataStore, JsonFileStore};
use kanban_service::{AppConfig, KanbanBackend, KanbanContext};
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tower::ServiceExt;

/// A log of every request a [`TestServer::start_recording`] router received,
/// as `(method, path)` in arrival order.
pub type RequestLog = Arc<Mutex<Vec<(Method, String)>>>;

/// One request a [`TestServer::start_recording_requests`] router received.
#[derive(Debug, Clone)]
pub struct RecordedRequest {
    pub method: Method,
    pub path: String,
    /// The raw query string without the leading `?`; `None` when absent.
    pub query: Option<String>,
    pub headers: HeaderMap,
}

impl RecordedRequest {
    /// Every `key=value` pair of the query, percent-decoded, in order.
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let Some(q) = &self.query else {
            return Vec::new();
        };
        reqwest::Url::parse(&format!("http://recorded/?{q}"))
            .map(|u| {
                u.query_pairs()
                    .map(|(k, v)| (k.into_owned(), v.into_owned()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn query_param(&self, key: &str) -> Option<String> {
        self.query_pairs()
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn has_query_param(&self, key: &str, value: &str) -> bool {
        self.query_param(key).as_deref() == Some(value)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }
}

/// A log of every request a [`TestServer::start_recording_requests`] router
/// received, query strings and headers included, in arrival order.
pub type RequestRecord = Arc<Mutex<Vec<RecordedRequest>>>;

/// `(method, path)` that a [`TestServer::start_with_fault`] router answers with a
/// bodiless `503 Service Unavailable` instead of routing, while armed.
pub type FaultSwitch = Arc<Mutex<Option<(&'static str, String)>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FaultMode {
    UntilDisarmed,
    Once,
}

/// Which log (if any) the request-recording middleware writes to. One
/// middleware serves both shapes; the enum keeps `start_recording`'s
/// `(method, path)`-only contract and `start_recording_requests`'s full
/// record from becoming near-duplicate closures.
enum Recorder {
    Paths(RequestLog),
    Requests(RequestRecord),
}

/// Build an `AppState` over a fresh `JsonDataStore` at `path`, for the
/// `tower::ServiceExt::oneshot` in-process route tests (as opposed to
/// `TestServer`'s real-socket harness below).
pub fn make_state(path: &std::path::Path) -> AppState {
    let backend: Arc<dyn KanbanBackend> =
        Arc::new(JsonDataStore::new(Arc::new(JsonFileStore::new(path))));
    let ctx = KanbanContext::open_deferred(backend, AppConfig::default());
    AppState::new(ctx)
}

/// Like [`make_state`], but over a real `SqliteBackend`.
pub async fn make_sqlite_state(path: &std::path::Path) -> AppState {
    let backend: Arc<dyn KanbanBackend> = Arc::new(
        kanban_persistence_sqlite::SqliteBackend::open(path.to_str().unwrap())
            .await
            .unwrap(),
    );
    let ctx = KanbanContext::open(backend, AppConfig::default())
        .await
        .unwrap();
    AppState::new(ctx)
}

/// Drive one request through `app::router` via `oneshot`, JSON-encoding `body` when present.
pub async fn send(state: &AppState, method: &str, uri: &str, body: Option<&Value>) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_string(v).unwrap())
        }
        None => Body::empty(),
    };
    app::router(state.clone())
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap()
}

/// Like [`send`], but with extra request headers.
pub async fn send_with_headers(
    state: &AppState,
    method: &str,
    uri: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_string(v).unwrap())
        }
        None => Body::empty(),
    };
    for (k, v) in headers {
        builder = builder.header(*k, *v);
    }
    app::router(state.clone())
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap()
}

pub async fn json_of(response: Response) -> Value {
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

pub struct TestServer {
    addr: SocketAddr,
    shutdown_tx: Option<oneshot::Sender<()>>,
    handle: JoinHandle<()>,
}

impl TestServer {
    /// Bind 127.0.0.1:0 (OS-assigned port), build AppState over a zero-I/O
    /// InMemoryStore-backed KanbanContext, spawn axum::serve with graceful
    /// shutdown, and return once the listener is bound (so base_url()/addr()
    /// are valid the moment start() returns -- no race with a test hitting
    /// the port before bind completes).
    pub async fn start() -> Self {
        Self::start_full(|_| {}, crate::layers::LayerConfig::default(), None, None).await
    }

    /// Like [`Self::start`], but runs `seed` against the fresh `KanbanContext`
    /// before the router starts serving, so a test can put the context in a
    /// state (e.g. an archived card) that no HTTP write route can reach.
    pub async fn start_with(seed: impl FnOnce(&mut KanbanContext)) -> Self {
        Self::start_full(seed, crate::layers::LayerConfig::default(), None, None).await
    }

    /// Like [`Self::start`], but with an explicit [`crate::layers::LayerConfig`].
    pub async fn start_with_layers(config: crate::layers::LayerConfig) -> Self {
        Self::start_full(|_| {}, config, None, None).await
    }

    /// Like [`Self::start_with`], but also returns a log of every request the
    /// router received, as `(method, path)` in arrival order. Recorded by an
    /// `axum::middleware::from_fn` layered on the router that
    /// [`crate::app::router_with`] returns.
    pub async fn start_recording(seed: impl FnOnce(&mut KanbanContext)) -> (Self, RequestLog) {
        let log: RequestLog = Arc::new(Mutex::new(Vec::new()));
        let server = Self::start_full(
            seed,
            crate::layers::LayerConfig::default(),
            Some(Recorder::Paths(log.clone())),
            None,
        )
        .await;
        (server, log)
    }

    /// Like [`Self::start_recording`], but keeps each request's query string
    /// and headers.
    pub async fn start_recording_requests(
        seed: impl FnOnce(&mut KanbanContext),
    ) -> (Self, RequestRecord) {
        let record: RequestRecord = Arc::new(Mutex::new(Vec::new()));
        let server = Self::start_full(
            seed,
            crate::layers::LayerConfig::default(),
            Some(Recorder::Requests(record.clone())),
            None,
        )
        .await;
        (server, record)
    }

    /// Like [`Self::start_recording_requests`], over a backend the caller
    /// opened (a `JsonDataStore` or `SqliteBackend` over a seeded file).
    pub async fn start_recording_requests_on(
        backend: Arc<dyn KanbanBackend>,
        seed: impl FnOnce(&mut KanbanContext),
    ) -> (Self, RequestRecord) {
        let record: RequestRecord = Arc::new(Mutex::new(Vec::new()));
        let server = Self::start_full_on(
            backend,
            seed,
            crate::layers::LayerConfig::default(),
            Some(Recorder::Requests(record.clone())),
            None,
        )
        .await;
        (server, record)
    }

    /// Like [`Self::start_with`], but also returns a [`FaultSwitch`]; every
    /// request not matching the armed `(method, path)` is served normally.
    pub async fn start_with_fault(seed: impl FnOnce(&mut KanbanContext)) -> (Self, FaultSwitch) {
        Self::start_with_fault_mode(seed, FaultMode::UntilDisarmed).await
    }

    /// Like [`Self::start_with_fault`], but the armed `(method, path)` answers
    /// 503 to its first matching request only and then disarms itself, so the
    /// switch reads `None` again once the fault has fired.
    pub async fn start_with_one_shot_fault(
        seed: impl FnOnce(&mut KanbanContext),
    ) -> (Self, FaultSwitch) {
        Self::start_with_fault_mode(seed, FaultMode::Once).await
    }

    async fn start_with_fault_mode(
        seed: impl FnOnce(&mut KanbanContext),
        mode: FaultMode,
    ) -> (Self, FaultSwitch) {
        let fault: FaultSwitch = Arc::new(Mutex::new(None));
        let server = Self::start_full(
            seed,
            crate::layers::LayerConfig::default(),
            None,
            Some((fault.clone(), mode)),
        )
        .await;
        (server, fault)
    }

    async fn start_full(
        seed: impl FnOnce(&mut KanbanContext),
        config: crate::layers::LayerConfig,
        recorder: Option<Recorder>,
        fault: Option<(FaultSwitch, FaultMode)>,
    ) -> Self {
        let backend: Arc<dyn KanbanBackend> = Arc::new(InMemoryStore::new());
        Self::start_full_on(backend, seed, config, recorder, fault).await
    }

    /// Serve a `KanbanContext` backed by a `JsonDataStore` at `path`.
    pub async fn start_on_json(path: &std::path::Path) -> Self {
        let backend: Arc<dyn KanbanBackend> =
            Arc::new(JsonDataStore::new(Arc::new(JsonFileStore::new(path))));
        Self::start_full_on(
            backend,
            |_| {},
            crate::layers::LayerConfig::default(),
            None,
            None,
        )
        .await
    }

    /// Serve a `KanbanContext` backed by a `SqliteBackend` at `path`.
    pub async fn start_on_sqlite(path: &std::path::Path) -> Self {
        let backend: Arc<dyn KanbanBackend> = Arc::new(
            kanban_persistence_sqlite::SqliteBackend::open(path.to_str().unwrap())
                .await
                .unwrap(),
        );
        Self::start_full_on(
            backend,
            |_| {},
            crate::layers::LayerConfig::default(),
            None,
            None,
        )
        .await
    }

    async fn start_full_on(
        backend: Arc<dyn KanbanBackend>,
        seed: impl FnOnce(&mut KanbanContext),
        config: crate::layers::LayerConfig,
        recorder: Option<Recorder>,
        fault: Option<(FaultSwitch, FaultMode)>,
    ) -> Self {
        let mut ctx = KanbanContext::open(backend, AppConfig::default())
            .await
            .unwrap();
        seed(&mut ctx);
        let state = AppState::new(ctx);

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let router = app::router_with(state, config);
        let router = match recorder {
            Some(Recorder::Paths(log)) => router.layer(middleware::from_fn(
                move |req: Request<Body>, next: Next| {
                    let log = log.clone();
                    async move {
                        log.lock()
                            .unwrap()
                            .push((req.method().clone(), req.uri().path().to_string()));
                        next.run(req).await
                    }
                },
            )),
            Some(Recorder::Requests(record)) => router.layer(middleware::from_fn(
                move |req: Request<Body>, next: Next| {
                    let record = record.clone();
                    async move {
                        record.lock().unwrap().push(RecordedRequest {
                            method: req.method().clone(),
                            path: req.uri().path().to_string(),
                            query: req.uri().query().map(|q| q.to_string()),
                            headers: req.headers().clone(),
                        });
                        next.run(req).await
                    }
                },
            )),
            None => router,
        };
        let router = match fault {
            Some((switch, mode)) => router.layer(middleware::from_fn(
                move |req: Request<Body>, next: Next| {
                    let switch = switch.clone();
                    async move {
                        let hit = {
                            let mut armed = switch.lock().unwrap();
                            let hit = matches!(
                                armed.as_ref(),
                                Some((method, path))
                                    if req.method().as_str() == *method && req.uri().path() == path.as_str()
                            );
                            if hit && mode == FaultMode::Once {
                                *armed = None;
                            }
                            hit
                        };
                        if hit {
                            return StatusCode::SERVICE_UNAVAILABLE.into_response();
                        }
                        next.run(req).await
                    }
                },
            )),
            None => router,
        };
        let handle = tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(async {
                    let _ = shutdown_rx.await;
                })
                .await
                .unwrap();
        });

        Self {
            addr,
            shutdown_tx: Some(shutdown_tx),
            handle,
        }
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub fn client(&self) -> reqwest::Client {
        reqwest::Client::new()
    }

    /// Send the graceful-shutdown signal and await the server task.
    pub async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = (&mut self.handle).await;
    }
}

impl Drop for TestServer {
    /// Safety net if a test panics before calling `shutdown()` -- aborts the
    /// spawned server task rather than leaking it for the rest of the test
    /// process. A no-op if `shutdown()` already ran.
    fn drop(&mut self) {
        self.handle.abort();
    }
}

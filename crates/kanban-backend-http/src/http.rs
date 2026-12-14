use crate::HttpBackend;
use futures_util::{stream, StreamExt};
use kanban_api::{ApiError, ErrorCode, Page};
use kanban_domain::{KanbanError, KanbanResult};
use serde::de::DeserializeOwned;

/// Page size requested for every list page: the server maximum.
const LIST_PAGE_SIZE: u32 = kanban_core::paginated_list::MAX_PAGE_SIZE as u32;

/// Maximum number of page requests one list walk keeps in flight.
pub(crate) const MAX_IN_FLIGHT: usize = 8;

pub(crate) fn map_error_response(status: reqwest::StatusCode, body: &str) -> KanbanError {
    match serde_json::from_str::<ApiError>(body) {
        Ok(api_err) => KanbanError::from(api_err),
        Err(_) => KanbanError::Internal(format!("HTTP {status}: {body}")),
    }
}

/// True when a 404 is the server reporting the entity itself missing (a
/// board-scoped list over an unknown board), never when the route is absent
/// or the failure carries some other status or error code.
pub(crate) fn is_entity_not_found(status: reqwest::StatusCode, body: &str) -> bool {
    status == reqwest::StatusCode::NOT_FOUND
        && serde_json::from_str::<ApiError>(body).is_ok_and(|err| err.code == ErrorCode::NotFound)
}

impl HttpBackend {
    pub(crate) async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> KanbanResult<Option<T>> {
        self.get_json_with_query(path, &[]).await
    }

    /// Like [`Self::get_json`], but attaches `query` via reqwest's own query
    /// builder rather than string interpolation, so a value is percent-encoded
    /// (and an empty value stays addressable) instead of corrupting the path.
    pub(crate) async fn get_json_with_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> KanbanResult<Option<T>> {
        let url = format!("{}{}", self.base_url(), path);
        let resp = self
            .client()
            .get(&url)
            .query(query)
            .send()
            .await
            .map_err(|e| KanbanError::Transport(e.to_string()))?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| KanbanError::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(map_error_response(status, &body));
        }
        serde_json::from_str(&body)
            .map(Some)
            .map_err(|e| KanbanError::Serialization(e.to_string()))
    }

    /// Deserializes each response as `Page<T>` and follows `total_pages` to
    /// completion, since `DataStore::list_*` returns the whole collection and
    /// cannot honestly return one page at a time.
    pub(crate) async fn get_json_list<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> KanbanResult<Vec<T>> {
        self.get_json_list_with_query(path, &[]).await
    }

    /// Like [`Self::get_json_list`], but sends `query` on every page request
    /// alongside `page`.
    ///
    /// Asks every page for `page_size=500` (the server maximum) and fetches
    /// the pages after the first concurrently, at most [`MAX_IN_FLIGHT`] at a
    /// time, concatenating them in page order.
    pub(crate) async fn get_json_list_with_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> KanbanResult<Vec<T>> {
        let (status, body) = self.send_list_page(path, query, 1).await?;
        let first: Page<T> = parse_list_page(status, &body)?;
        let mut out = first.items;
        out.extend(
            self.walk_remaining_pages(path, query, first.total_pages)
                .await?,
        );
        Ok(out)
    }

    /// Like [`Self::get_json_list_with_query`], but a first page that is a
    /// 404 entity-not-found reads as an empty collection instead of an error.
    /// This lets a board-scoped list skip its parent pre-GET: a missing board
    /// and an empty list are the same answer, while a 404 from a route that
    /// does not exist at all still surfaces as an error.
    pub(crate) async fn get_json_list_or_empty<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> KanbanResult<Vec<T>> {
        let (status, body) = self.send_list_page(path, query, 1).await?;
        if is_entity_not_found(status, &body) {
            return Ok(Vec::new());
        }
        let first: Page<T> = parse_list_page(status, &body)?;
        let mut out = first.items;
        out.extend(
            self.walk_remaining_pages(path, query, first.total_pages)
                .await?,
        );
        Ok(out)
    }

    /// Fetches pages 2 through `total_pages` of a list walk concurrently, at
    /// most [`MAX_IN_FLIGHT`] at a time, concatenating them in page order.
    async fn walk_remaining_pages<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        total_pages: u32,
    ) -> KanbanResult<Vec<T>> {
        if total_pages <= 1 {
            return Ok(Vec::new());
        }
        let rest: Vec<KanbanResult<Page<T>>> = stream::iter(2..=total_pages)
            .map(|page| async move {
                let (status, body) = self.send_list_page(path, query, page).await?;
                parse_list_page(status, &body)
            })
            .buffered(MAX_IN_FLIGHT)
            .collect()
            .await;
        let mut out = Vec::new();
        for page in rest {
            out.extend(page?.items);
        }
        Ok(out)
    }

    /// Sends one page request of a list walk, asking for the server's maximum
    /// page size so a whole collection costs as few round trips as possible,
    /// and hands the raw status and body back for the caller to interpret.
    async fn send_list_page(
        &self,
        path: &str,
        query: &[(&str, &str)],
        page: u32,
    ) -> KanbanResult<(reqwest::StatusCode, String)> {
        let url = format!("{}{}", self.base_url(), path);
        let resp = self
            .client()
            .get(&url)
            .query(&[("page", page), ("page_size", LIST_PAGE_SIZE)])
            .query(query)
            .send()
            .await
            .map_err(|e| KanbanError::Transport(e.to_string()))?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| KanbanError::Transport(e.to_string()))?;
        Ok((status, body))
    }
}

/// Parses one list-page body into a `Page<T>`, mapping a non-success status to
/// the same error [`map_error_response`] produces everywhere else in the client.
fn parse_list_page<T: DeserializeOwned>(
    status: reqwest::StatusCode,
    body: &str,
) -> KanbanResult<Page<T>> {
    if !status.is_success() {
        return Err(map_error_response(status, body));
    }
    serde_json::from_str(body).map_err(|e| KanbanError::Serialization(e.to_string()))
}

#[cfg(test)]
mod tests {
    use crate::HttpBackend;
    use kanban_api::BoardResponse;
    use kanban_server::test_helpers::TestServer;

    #[tokio::test(flavor = "multi_thread")]
    async fn test_get_json_maps_a_non_404_error_status_to_err_rather_than_ok_none() {
        let server = TestServer::start().await;
        let backend = HttpBackend::new(&server.base_url()).unwrap();

        let result: kanban_domain::KanbanResult<Option<BoardResponse>> =
            tokio::task::spawn_blocking(move || {
                backend.block_on(backend.get_json::<BoardResponse>("/v1/boards/not-a-uuid"))
            })
            .await
            .unwrap();

        assert!(
            result.is_err(),
            "a 400 from the Path extractor must not be reported as Ok(None): {result:?}"
        );

        server.shutdown().await;
    }

    #[test]
    fn test_an_entity_not_found_404_reads_as_empty_but_another_404_body_fails() {
        assert!(
            super::is_entity_not_found(
                reqwest::StatusCode::NOT_FOUND,
                r#"{"code":"NOT_FOUND","message":"Board not found"}"#
            ),
            "a 404 carrying an entity-not-found error must be recognised"
        );
        assert!(
            !super::is_entity_not_found(
                reqwest::StatusCode::NOT_FOUND,
                r#"{"code":"INTERNAL","message":"boom"}"#
            ),
            "a 404 with a different error code is not an entity-not-found"
        );
        assert!(
            !super::is_entity_not_found(reqwest::StatusCode::NOT_FOUND, ""),
            "an empty 404 body from a missing route is not an entity-not-found"
        );
        assert!(
            !super::is_entity_not_found(reqwest::StatusCode::OK, r#"{"code":"NOT_FOUND"}"#),
            "only a 404 status counts"
        );
    }
}

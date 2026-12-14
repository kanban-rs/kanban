use crate::HttpBackend;
use futures_util::{stream, StreamExt};
use kanban_api::{ApiError, Page};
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

#[allow(dead_code)]
pub(crate) fn is_entity_not_found(_status: reqwest::StatusCode, _body: &str) -> bool {
    false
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
        let first: Page<T> = self.get_list_page(path, query, 1).await?;
        let total_pages = first.total_pages;
        let mut out = first.items;
        if total_pages > 1 {
            let rest: Vec<KanbanResult<Page<T>>> = stream::iter(2..=total_pages)
                .map(|page| self.get_list_page(path, query, page))
                .buffered(MAX_IN_FLIGHT)
                .collect()
                .await;
            for page in rest {
                out.extend(page?.items);
            }
        }
        Ok(out)
    }

    /// Fetches one page of a list walk, asking for the server's maximum page
    /// size so a whole collection costs as few round trips as possible.
    async fn get_list_page<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        page: u32,
    ) -> KanbanResult<Page<T>> {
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
        if !status.is_success() {
            return Err(map_error_response(status, &body));
        }
        serde_json::from_str(&body).map_err(|e| KanbanError::Serialization(e.to_string()))
    }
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

//! The client version contract: which `X-Kanban-Client-Version` contract a
//! request was made under, resolved once per request in a middleware into a
//! request extension, and mapped to named behaviours by a single resolver.
//!
//! The header is unauthenticated and for compatibility only: a server must
//! never grant or refuse anything on it. An absent header — or one that does
//! not parse — means the legacy contract (released clients, scripts, curl),
//! which keeps today's full card lists.

pub use kanban_service::api::CLIENT_VERSION_HEADER;

/// A `MAJOR.MINOR.PATCH` client version, with any `-pre`/`+build` suffix
/// ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClientVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl ClientVersion {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// `MAJOR.MINOR.PATCH`, optionally followed by `-pre` and/or `+build`,
    /// which are ignored. Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        let without_build = raw.split_once('+').map_or(raw, |(v, _)| v);
        let core = without_build
            .split_once('-')
            .map_or(without_build, |(v, _)| v);
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self::new(major, minor, patch))
    }
}

/// The compatibility contract a request was made under, from
/// `X-Kanban-Client-Version`. Unauthenticated and for compatibility only:
/// never grant or refuse anything on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientContract {
    /// No header, a non-UTF-8 value, or an unparseable version.
    Legacy,
    Versioned(ClientVersion),
}

impl ClientContract {
    pub fn from_headers(headers: &axum::http::HeaderMap) -> Self {
        headers
            .get(CLIENT_VERSION_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(ClientVersion::parse)
            .map_or(Self::Legacy, Self::Versioned)
    }
}

/// How `GET /v1/boards/{board_id}/cards` treats `description`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardListDescriptions {
    /// Every listed card carries its description (the pre-0.12 shape).
    Always,
    /// Descriptions only with `?include=description`.
    OnRequest,
}

/// Every behaviour that depends on the client contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractBehaviour {
    pub card_list_descriptions: CardListDescriptions,
}

/// The first client version that understands the card-list description
/// opt-in.
const CARD_LIST_OPT_IN_SINCE: ClientVersion = ClientVersion::new(0, 11, 0);

/// The only place client versions are compared.
pub fn behaviour_for(contract: ClientContract) -> ContractBehaviour {
    let card_list_descriptions = match contract {
        ClientContract::Versioned(v) if v >= CARD_LIST_OPT_IN_SINCE => {
            CardListDescriptions::OnRequest
        }
        ClientContract::Versioned(_) | ClientContract::Legacy => CardListDescriptions::Always,
    };
    ContractBehaviour {
        card_list_descriptions,
    }
}

/// Parses the header once and stores the contract as a request extension.
pub async fn resolve_client_contract(
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let contract = ClientContract::from_headers(req.headers());
    match contract {
        ClientContract::Legacy => {
            tracing::debug!(client_contract = "legacy", "client contract")
        }
        ClientContract::Versioned(v) => tracing::debug!(
            client_contract = "versioned",
            client_version = %format_args!("{}.{}.{}", v.major, v.minor, v.patch),
            "client contract"
        ),
    }
    req.extensions_mut().insert(contract);
    next.run(req).await
}

/// Reads the contract the middleware stored. A router built without the
/// middleware answers `Legacy`, the safe default.
impl<S: Send + Sync> axum::extract::FromRequestParts<S> for ClientContract {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        Ok(parts
            .extensions
            .get::<ClientContract>()
            .copied()
            .unwrap_or(ClientContract::Legacy))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    fn headers_with(value: &[u8]) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(
            CLIENT_VERSION_HEADER,
            HeaderValue::from_bytes(value).unwrap(),
        );
        h
    }

    #[test]
    fn test_client_version_parse_accepts_major_minor_patch() {
        assert_eq!(
            ClientVersion::parse("0.11.0"),
            Some(ClientVersion::new(0, 11, 0))
        );
        assert_eq!(
            ClientVersion::parse("1.2.3"),
            Some(ClientVersion::new(1, 2, 3))
        );
    }

    #[test]
    fn test_client_version_parse_ignores_pre_release_and_build_suffixes() {
        assert_eq!(
            ClientVersion::parse("0.12.0-rc.1"),
            Some(ClientVersion::new(0, 12, 0))
        );
        assert_eq!(
            ClientVersion::parse("0.12.0+abc"),
            Some(ClientVersion::new(0, 12, 0))
        );
        assert_eq!(
            ClientVersion::parse("0.12.0-rc.1+abc"),
            Some(ClientVersion::new(0, 12, 0))
        );
    }

    #[test]
    fn test_client_version_parse_rejects_malformed_values() {
        for bad in ["", "abc", "1.2", "1.2.3.4", "1.x.0"] {
            assert_eq!(
                ClientVersion::parse(bad),
                None,
                "expected {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn test_contract_from_headers_is_versioned_for_a_valid_header() {
        let contract = ClientContract::from_headers(&headers_with(b"0.13.2"));
        assert_eq!(
            contract,
            ClientContract::Versioned(ClientVersion::new(0, 13, 2))
        );
    }

    #[test]
    fn test_contract_from_headers_is_legacy_without_the_header() {
        let contract = ClientContract::from_headers(&HeaderMap::new());
        assert_eq!(contract, ClientContract::Legacy);
    }

    #[test]
    fn test_contract_from_headers_is_legacy_for_a_malformed_header() {
        let contract = ClientContract::from_headers(&headers_with(b"not-a-version"));
        assert_eq!(contract, ClientContract::Legacy);
    }

    #[test]
    fn test_contract_from_headers_is_legacy_for_a_non_utf8_header() {
        let contract = ClientContract::from_headers(&headers_with(&[0xff, 0xfe]));
        assert_eq!(contract, ClientContract::Legacy);
    }

    #[test]
    fn test_behaviour_for_legacy_keeps_card_list_descriptions_always() {
        let b = behaviour_for(ClientContract::Legacy);
        assert_eq!(b.card_list_descriptions, CardListDescriptions::Always);
    }

    #[test]
    fn test_behaviour_for_a_version_below_the_floor_keeps_descriptions_always() {
        let b = behaviour_for(ClientContract::Versioned(ClientVersion::new(0, 10, 0)));
        assert_eq!(b.card_list_descriptions, CardListDescriptions::Always);
    }

    #[test]
    fn test_behaviour_for_the_running_version_makes_card_list_descriptions_on_request() {
        let running =
            ClientVersion::parse(kanban_core::KANBAN_VERSION).expect("the running version parses");
        let b = behaviour_for(ClientContract::Versioned(running));
        assert_eq!(b.card_list_descriptions, CardListDescriptions::OnRequest);
    }

    #[test]
    fn test_card_list_opt_in_floor_is_not_above_the_running_version() {
        let running =
            ClientVersion::parse(kanban_core::KANBAN_VERSION).expect("the running version parses");
        assert!(
            CARD_LIST_OPT_IN_SINCE <= running,
            "floor {CARD_LIST_OPT_IN_SINCE:?} must not exceed the running version {running:?}"
        );
    }
}

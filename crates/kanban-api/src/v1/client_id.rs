/// Wire name of the unauthenticated, client-supplied identity header.
/// Lowercase, so it is usable with `http::HeaderName::from_static`. Shared by
/// the server's extractor and HTTP clients so the two cannot drift.
pub const CLIENT_ID_HEADER: &str = "x-kanban-client-id";

/// Wire name of the header carrying the calling client's
/// `kanban_core::KANBAN_VERSION`. Unauthenticated and for compatibility only:
/// a server must never grant or refuse anything on it.
pub const CLIENT_VERSION_HEADER: &str = "x-kanban-client-version";

#[cfg(test)]
mod tests {
    use super::{CLIENT_ID_HEADER, CLIENT_VERSION_HEADER};

    #[test]
    fn test_client_id_header_is_the_lowercase_wire_name() {
        assert_eq!(CLIENT_ID_HEADER, "x-kanban-client-id");
    }

    #[test]
    fn test_client_version_header_constant_is_the_lowercase_wire_name() {
        assert_eq!(CLIENT_VERSION_HEADER, "x-kanban-client-version");
    }
}

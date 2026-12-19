/// Query parameter of `GET /v1/boards/{board_id}/cards` naming fields to add
/// to each listed card.
pub const CARD_LIST_INCLUDE_PARAM: &str = "include";

/// The `?include=` token that adds `description` to each listed card.
pub const CARD_LIST_INCLUDE_DESCRIPTION: &str = "description";

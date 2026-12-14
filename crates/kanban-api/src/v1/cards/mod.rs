mod archived_response;
mod batch;
mod conversions;
mod requests;
mod response;

/// The most card ids one `GET /v1/cards?ids=` request may name. Keeps the
/// URL under ~4 KB (100 x 37 bytes) for proxies that cap request lines.
pub const MAX_CARD_IDS_PER_REQUEST: usize = 100;

pub use archived_response::ArchivedCardResponse;
pub use batch::{
    BatchArchiveRequest, BatchAssignSprintRequest, BatchFailure, BatchMoveRequest,
    BatchOperationResponse, BatchUpdateItem, BatchUpdateRequest,
};
pub use requests::{CreateCardRequest, ReplaceCardRequest, UpdateCardRequest};
pub use response::CardResponse;

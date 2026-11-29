//! Redirects: the live snapshot, the redirect listener, the rule routes, and the domain access
//! check the domain routes share.

pub mod authz;
mod body;
pub mod csv;
pub mod listener;
mod live;
pub mod query;
pub(crate) mod rules;
pub mod store;

use uuid::Uuid;

use crate::access::ApiError;

pub use body::RequestBody;
pub use live::{Live, View};
pub use rules::routes;

/// An id from the path. One that is no UUID names nothing: 404.
pub fn parse_id(text: &str) -> Result<Uuid, ApiError> {
    Uuid::try_parse(text).map_err(|_| ApiError::not_found())
}

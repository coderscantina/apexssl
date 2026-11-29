//! Redirects: the live snapshot, the redirect listener, the rule routes, and the access and
//! error types the domain routes share.

pub mod authz;
mod body;
mod csv;
mod error;
pub mod listener;
mod live;
pub mod query;
mod rules;
pub mod store;

use uuid::Uuid;

pub use body::RequestBody;
pub use error::ApiError;
pub use live::{Live, View};
pub use rules::routes;

/// An id from the path. One that is no UUID names nothing: 404.
pub fn parse_id(text: &str) -> Result<Uuid, ApiError> {
    Uuid::try_parse(text).map_err(|_| ApiError::not_found())
}

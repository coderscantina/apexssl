//! The request body of a write, read after the access checks so errors answer in the order of
//! the API contract.

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::http::header::CONTENT_TYPE;
use serde::de::DeserializeOwned;

use crate::redirects::ApiError;

pub struct RequestBody {
    /// The media type without parameters, lowercased.
    pub media_type: Option<String>,
    pub bytes: Bytes,
}

impl RequestBody {
    /// The body as JSON of type `T`: 400 for a wrong content type or malformed JSON, 422 for
    /// JSON of the wrong shape.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, ApiError> {
        if self.media_type.as_deref() != Some("application/json") {
            return Err(ApiError::bad_request("send the body as application/json"));
        }
        serde_json::from_slice(&self.bytes).map_err(|error| match error.classify() {
            serde_json::error::Category::Data => ApiError::new(
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                "validation",
                error.to_string(),
            ),
            _ => ApiError::bad_request(format!("malformed JSON: {error}")),
        })
    }
}

impl<S: Send + Sync> FromRequest<S> for RequestBody {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        let media_type = request
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .map(|value| value.trim().to_ascii_lowercase());
        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(|rejection| {
                if rejection.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::too_large("the body is over the limit")
                } else {
                    ApiError::bad_request(rejection.body_text())
                }
            })?;
        Ok(Self { media_type, bytes })
    }
}

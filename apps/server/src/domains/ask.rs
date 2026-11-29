//! The internal listener: Caddy's ask endpoint, answered from the live snapshot only.

use std::collections::HashMap;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::get;

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/internal/tls-allowed", get(tls_allowed))
        .fallback(async || StatusCode::NOT_FOUND)
        .with_state(state)
}

/// 200 when Caddy may get a certificate for `domain`, 404 otherwise.
async fn tls_allowed(
    State(state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> StatusCode {
    let allowed = query
        .get("domain")
        .is_some_and(|name| state.live.view().tls_allowed(&name.to_ascii_lowercase()));
    if allowed {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

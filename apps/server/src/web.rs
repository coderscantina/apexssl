//! The built admin UI from `APEXSSL_WEB_DIR`, after holocron's `http/web.rs`.

use std::path::{Path, PathBuf};

use axum::Router;
use axum::extract::Request;
use axum::handler::HandlerWithoutStateExt;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use tower_http::services::{ServeDir, ServeFile};

use crate::access::ApiError;

const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const REVALIDATE: &str = "no-cache";

/// Files of `dir`, and `index.html` for client routes. A missing hashed asset is a 404, never
/// `index.html` under an immutable cache header.
pub fn router(dir: &Path) -> Router {
    let index = dir.join("index.html");
    let client = move |request: Request| client_route(index.clone(), request);
    Router::new()
        .nest_service("/assets", ServeDir::new(dir.join("assets")))
        .fallback_service(
            ServeDir::new(dir)
                .call_fallback_on_method_not_allowed(true)
                .fallback(client.into_service()),
        )
        .layer(middleware::from_fn(cache_control))
}

/// `index.html` for a `GET` or `HEAD` of a path without a file extension. Below `/api/` the
/// API's 404.
async fn client_route(index: PathBuf, request: Request) -> Response {
    let path = request.uri().path();
    if path.starts_with("/api/") {
        return ApiError::not_found().into_response();
    }
    let last = path.rsplit('/').next().unwrap_or_default();
    let read = matches!(*request.method(), Method::GET | Method::HEAD);
    if !read || last.contains('.') {
        return StatusCode::NOT_FOUND.into_response();
    }
    match ServeFile::new(index).try_call(request).await {
        Ok(response) => response.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Hashed files under `/assets/` never change. `index.html` and everything else revalidates.
async fn cache_control(request: Request, next: Next) -> Response {
    let hashed = request.uri().path().starts_with("/assets/");
    let mut response = next.run(request).await;
    let value = if hashed && response.status().is_success() {
        IMMUTABLE
    } else {
        REVALIDATE
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    response
}

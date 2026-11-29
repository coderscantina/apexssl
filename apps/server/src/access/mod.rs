//! Who may do what, per the access contract. Every API handler resolves a [`Principal`] and
//! checks it before it reads the body or touches a resource:
//!
//! ```ignore
//! async fn handler(State(state): State<AppState>, principal: Principal, ApiPath(id): ApiPath<Uuid>, body: Body) -> Result<.., ApiError> {
//!     principal.require(&state.db, project_id, AccessRole::Editor).await?; // 404, then 403
//!     let input: Input = body.json()?;                                       // 400, 422
//!     ...
//! }
//! ```
//!
//! The extractor answers 401, [`Principal::require`] the project checks, [`Principal::user`]
//! and [`Principal::admin`] the instance checks. [`guard_writes`] runs before all of them and
//! refuses browser writes without the `Origin` and marker header.

mod error;
mod principal;
pub mod secret;

pub use error::ApiError;
pub use principal::{Principal, SESSION_COOKIE, SessionUser, TOKEN_PREFIX, TokenPrincipal};

use apexssl_protocol::{ErrorCode, Page, Role, TokenRole};
use axum::body::Bytes;
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::state::AppState;

/// The marker header every browser write sends, with the value `1`.
pub const REQUEST_MARKER: &str = "x-apexssl-request";

/// Refuses a write that carries no bearer token unless its `Origin` is the public URL's origin
/// and it sends the marker header. A cross-site form or link can do neither.
pub async fn guard_writes(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    let exempt = matches!(*request.method(), Method::GET | Method::HEAD)
        || headers.contains_key(header::AUTHORIZATION);
    let marked = headers
        .get(REQUEST_MARKER)
        .is_some_and(|value| value == "1");
    let same_origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|origin| origin.eq_ignore_ascii_case(&state.identity.origin));
    if exempt || (marked && same_origin) {
        next.run(request).await
    } else {
        ApiError::new(
            ErrorCode::BadOrigin,
            "writes need the Origin of this instance and the x-apexssl-request header",
        )
        .into_response()
    }
}

/// Path parameters. A value that does not parse, such as an id that is not a UUID, cannot name
/// anything and answers 404.
pub struct ApiPath<T>(pub T);

impl<T, S> FromRequestParts<S> for ApiPath<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(value)| ApiPath(value))
            .map_err(|_| ApiError::not_found())
    }
}

/// A request body, read but not yet parsed, so that the access check runs first.
pub struct Body {
    bytes: Bytes,
    json: bool,
}

impl Body {
    /// Parses the body as JSON: 400 `bad_request` for a wrong content type or malformed JSON,
    /// 422 `validation` for JSON of the wrong shape, unknown fields included.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, ApiError> {
        if !self.json {
            return Err(ApiError::bad_request("send the body as application/json"));
        }
        serde_json::from_slice(&self.bytes).map_err(|error| match error.classify() {
            serde_json::error::Category::Data => {
                ApiError::new(ErrorCode::Validation, error.to_string())
            }
            _ => ApiError::bad_request(format!("malformed JSON: {error}")),
        })
    }
}

impl<S: Send + Sync> FromRequest<S> for Body {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        let json = is_json(request.headers());
        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(|rejection| {
                if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::new(ErrorCode::TooLarge, "the body is over the limit")
                } else {
                    ApiError::bad_request("the body could not be read")
                }
            })?;
        Ok(Self { bytes, json })
    }
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"))
}

/// Parses the query string after the access check: 400 `bad_request` on any problem.
pub fn query<T: DeserializeOwned>(uri: &Uri) -> Result<T, ApiError> {
    Query::<T>::try_from_uri(uri)
        .map(|Query(value)| value)
        .map_err(|error| ApiError::bad_request(error.body_text()))
}

/// `limit` and `cursor` of a paged list, ordered by id.
pub struct Paging {
    pub limit: u32,
    /// The id of the last item of the page before.
    pub after: Option<Uuid>,
}

const DEFAULT_LIMIT: u32 = 100;
const MAX_LIMIT: u32 = 1_000;

impl Paging {
    pub fn new(limit: Option<u32>, cursor: Option<&str>) -> Result<Self, ApiError> {
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(ApiError::bad_request("limit is 1 to 1000"));
        }
        let after = cursor
            .map(|cursor| {
                URL_SAFE_NO_PAD
                    .decode(cursor)
                    .ok()
                    .and_then(|bytes| Uuid::from_slice(&bytes).ok())
                    .ok_or_else(|| ApiError::bad_request("bad cursor"))
            })
            .transpose()?;
        Ok(Self { limit, after })
    }

    /// Rows to fetch: one more than the page, to know whether another page follows.
    pub fn fetch(&self) -> i64 {
        i64::from(self.limit) + 1
    }

    /// The page of `rows`, fetched with [`fetch`](Self::fetch) in id order.
    pub fn page<T>(&self, mut rows: Vec<T>, id: impl Fn(&T) -> Uuid) -> Page<T> {
        let more = rows.len() > self.limit as usize;
        rows.truncate(self.limit as usize);
        let next_cursor = more
            .then(|| {
                rows.last()
                    .map(|last| URL_SAFE_NO_PAD.encode(id(last).as_bytes()))
            })
            .flatten();
        Page {
            items: rows,
            next_cursor,
        }
    }
}

/// A list that is not paged.
pub fn whole<T>(items: Vec<T>) -> Page<T> {
    Page {
        items,
        next_cursor: None,
    }
}

/// The text of `role` in the database.
pub fn db_role(role: Role) -> &'static str {
    match role {
        Role::Owner => "owner",
        Role::Editor => "editor",
        Role::Viewer => "viewer",
    }
}

pub fn parse_role(text: &str) -> Result<Role, ApiError> {
    match text {
        "owner" => Ok(Role::Owner),
        "editor" => Ok(Role::Editor),
        "viewer" => Ok(Role::Viewer),
        other => Err(ApiError::internal(format!("unknown role {other:?}"))),
    }
}

pub fn db_token_role(role: TokenRole) -> &'static str {
    db_role(role.into())
}

pub fn parse_token_role(text: &str) -> Result<TokenRole, ApiError> {
    match parse_role(text)? {
        Role::Editor => Ok(TokenRole::Editor),
        Role::Viewer => Ok(TokenRole::Viewer),
        Role::Owner => Err(ApiError::internal("a token with the owner role")),
    }
}

/// A `LIKE ... ESCAPE '\'` pattern that matches text containing `q`.
pub fn contains_pattern(q: &str) -> String {
    let escaped = q
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

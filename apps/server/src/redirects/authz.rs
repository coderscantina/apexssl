//! Authorization and audit for the domain, rule and settings routes. Every handler calls
//! these functions and nothing else for access and audit.
//!
//! PLACEHOLDER until milestone 03 lands: [`require`], [`require_admin`] and
//! [`visible_projects`] allow every request, and [`audit`] writes nothing. The integration
//! role replaces their bodies with the `access` check and the `audit` writer, and deletes the
//! test `the_authz_placeholder_allows_anonymous_requests` in `tests/domains.rs`, which fails
//! once the real check refuses an anonymous request.

use axum::http::HeaderMap;
use serde_json::Value;
use sqlx::SqliteConnection;
use uuid::Uuid;

use crate::redirects::ApiError;
use crate::state::AppState;

/// The least role a call needs in a project. An admin counts as owner everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Viewer,
    Editor,
    Owner,
}

/// Who made a request, for `created_by` columns and audit entries.
#[derive(Debug, Clone, Default)]
pub struct Caller {
    /// The signed-in user, None for API tokens and the lifecycle worker.
    pub user_id: Option<Uuid>,
}

/// Checks that the request may act on `project_id` with at least `role`: 401, then 404 when
/// the project is not visible, then 403. The placeholder only checks that the project exists.
pub async fn require(
    state: &AppState,
    _headers: &HeaderMap,
    project_id: Uuid,
    _role: Role,
) -> Result<Caller, ApiError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE id = ?)")
        .bind(project_id)
        .fetch_one(&state.db)
        .await?;
    if !exists {
        return Err(ApiError::not_found());
    }
    Ok(Caller::default())
}

/// Checks that the request comes from an instance admin: 401, then 403.
pub async fn require_admin(_state: &AppState, _headers: &HeaderMap) -> Result<Caller, ApiError> {
    Ok(Caller::default())
}

/// The projects whose domains the caller sees: None for every project.
pub async fn visible_projects(
    _state: &AppState,
    _headers: &HeaderMap,
) -> Result<Option<Vec<Uuid>>, ApiError> {
    Ok(None)
}

/// One audit log entry, written in the transaction of the write it records.
pub struct Audit<'a> {
    /// None for an instance entry.
    pub project_id: Option<Uuid>,
    /// One of the actions of the API contract, for example `rule.create`.
    pub action: &'static str,
    pub target_kind: &'static str,
    pub target_id: Option<Uuid>,
    pub target_label: &'a str,
    pub domain_id: Option<Uuid>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// Writes an audit entry for `caller`, or for the lifecycle worker when `caller` is None.
pub async fn audit(
    _conn: &mut SqliteConnection,
    _caller: Option<&Caller>,
    _entry: Audit<'_>,
) -> Result<(), ApiError> {
    Ok(())
}

/// [`require`] for the project of a domain. 404 when the domain does not exist. Returns the
/// project and the caller.
pub async fn require_domain(
    state: &AppState,
    headers: &HeaderMap,
    domain_id: Uuid,
    role: Role,
) -> Result<(Uuid, Caller), ApiError> {
    let project_id = crate::redirects::store::project_of(&state.db, domain_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let caller = require(state, headers, project_id, role).await?;
    Ok((project_id, caller))
}

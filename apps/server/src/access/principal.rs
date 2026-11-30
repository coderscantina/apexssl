use apexssl_protocol::{AccessRole, ActorKind, Role, TokenRole};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, header};
use sqlx::SqliteExecutor;
use uuid::Uuid;

use super::{ApiError, parse_role, parse_token_role, secret};
use crate::audit::Actor;
use crate::state::AppState;

/// Name of the session cookie.
pub const SESSION_COOKIE: &str = "apexssl_session";
/// Prefix of an API token secret.
pub const TOKEN_PREFIX: &str = "apx_";
/// `last_seen_at` and `last_used_at` are written at most this often.
const TOUCH_EVERY_MS: i64 = 60_000;

/// Who sends a request: a signed-in user or an API token. As an extractor it answers 401
/// `unauthenticated` when the request carries neither.
#[derive(Debug, Clone)]
pub enum Principal {
    User(SessionUser),
    Token(TokenPrincipal),
}

#[derive(Debug, Clone)]
pub struct SessionUser {
    pub id: Uuid,
    pub name: String,
    pub is_admin: bool,
    pub session_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct TokenPrincipal {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub role: TokenRole,
}

impl Principal {
    /// Checks that the principal holds at least `need` in `project_id`, and answers the role it
    /// holds there (an admin holds owner everywhere).
    ///
    /// Refuses in the order of the API contract: 404 `not_found` when the project does not
    /// exist or is not visible to the principal, then 403 `forbidden` naming `need`. `need` is
    /// `Admin` for admin-only calls on a project resource, such as moving a domain.
    pub async fn require(
        &self,
        db: impl SqliteExecutor<'_>,
        project_id: Uuid,
        need: AccessRole,
    ) -> Result<Role, ApiError> {
        let held = match self {
            Principal::Token(token) => {
                (token.project_id == project_id).then_some(Role::from(token.role))
            }
            Principal::User(user) => {
                let row: Option<Option<String>> = sqlx::query_scalar(
                    "SELECT m.role FROM projects p
                     LEFT JOIN memberships m ON m.project_id = p.id AND m.user_id = ?
                     WHERE p.id = ?",
                )
                .bind(user.id)
                .bind(project_id)
                .fetch_optional(db)
                .await?;
                match row {
                    None => None,
                    Some(_) if user.is_admin => Some(Role::Owner),
                    Some(role) => role.as_deref().map(parse_role).transpose()?,
                }
            }
        };
        let held = held.ok_or_else(ApiError::not_found)?;
        let allowed = match need {
            AccessRole::Admin => self.is_admin(),
            AccessRole::Owner => held.at_least(Role::Owner),
            AccessRole::Manager => held.at_least(Role::Manager),
            AccessRole::Editor => held.at_least(Role::Editor),
            AccessRole::Viewer => true,
        };
        if allowed {
            Ok(held)
        } else {
            Err(ApiError::forbidden(Some(need)))
        }
    }

    /// The signed-in user. API tokens get 403 `forbidden`.
    pub fn user(&self) -> Result<&SessionUser, ApiError> {
        match self {
            Principal::User(user) => Ok(user),
            Principal::Token(_) => Err(ApiError::forbidden(None)),
        }
    }

    /// The signed-in instance admin. Everyone else gets 403 `forbidden` naming `admin`.
    pub fn admin(&self) -> Result<&SessionUser, ApiError> {
        match self {
            Principal::User(user) if user.is_admin => Ok(user),
            _ => Err(ApiError::forbidden(Some(AccessRole::Admin))),
        }
    }

    pub fn is_admin(&self) -> bool {
        matches!(self, Principal::User(user) if user.is_admin)
    }

    /// Who the audit log names for this principal's writes.
    pub fn actor(&self) -> Actor {
        match self {
            Principal::User(user) => Actor::new(ActorKind::User, Some(user.id), &user.name),
            Principal::Token(token) => Actor::new(ActorKind::Token, Some(token.id), &token.name),
        }
    }
}

impl FromRequestParts<AppState> for Principal {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let now = state.now();
        // A request with an Authorization header is a token request and ignores the cookie.
        if let Some(value) = parts.headers.get(header::AUTHORIZATION) {
            let secret = value
                .to_str()
                .ok()
                .and_then(|value| value.strip_prefix("Bearer "))
                .and_then(|token| token.strip_prefix(TOKEN_PREFIX))
                .filter(|secret| secret::well_formed(secret))
                .ok_or_else(ApiError::unauthenticated)?;
            return token(state, secret, now).await;
        }
        let cookie = session_cookie(&parts.headers)
            .filter(|token| secret::well_formed(token))
            .ok_or_else(ApiError::unauthenticated)?;
        session(state, cookie, now).await
    }
}

/// The session cookie's value, if the request has one.
pub fn session_cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == SESSION_COOKIE)
        .map(|(_, value)| value)
}

async fn session(state: &AppState, token: &str, now: i64) -> Result<Principal, ApiError> {
    let row: Option<(Uuid, i64, Uuid, String, bool)> = sqlx::query_as(
        "SELECT s.id, s.last_seen_at, u.id, u.name, u.is_admin
         FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ? AND s.expires_at > ?",
    )
    .bind(secret::digest(token))
    .bind(now)
    .fetch_optional(&state.db)
    .await?;
    let (session_id, last_seen_at, id, name, is_admin) =
        row.ok_or_else(ApiError::unauthenticated)?;
    if now - last_seen_at >= TOUCH_EVERY_MS {
        let mut tx = state.db.begin().await?;
        sqlx::query("UPDATE sessions SET last_seen_at = ? WHERE id = ?")
            .bind(now)
            .bind(session_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE users SET last_seen_at = ? WHERE id = ?")
            .bind(now)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
    }
    Ok(Principal::User(SessionUser {
        id,
        name,
        is_admin,
        session_id,
    }))
}

async fn token(state: &AppState, secret: &str, now: i64) -> Result<Principal, ApiError> {
    let row: Option<(Uuid, Uuid, String, String, Option<i64>)> = sqlx::query_as(
        "SELECT id, project_id, name, role, last_used_at FROM api_tokens WHERE token_hash = ?",
    )
    .bind(secret::digest(secret))
    .fetch_optional(&state.db)
    .await?;
    let (id, project_id, name, role, last_used_at) = row.ok_or_else(ApiError::unauthenticated)?;
    if last_used_at.is_none_or(|at| now - at >= TOUCH_EVERY_MS) {
        sqlx::query("UPDATE api_tokens SET last_used_at = ? WHERE id = ?")
            .bind(now)
            .bind(id)
            .execute(&state.db)
            .await?;
    }
    Ok(Principal::Token(TokenPrincipal {
        id,
        project_id,
        name,
        role: parse_token_role(&role)?,
    }))
}

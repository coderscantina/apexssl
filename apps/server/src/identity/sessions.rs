//! Sign-in, sign-out, the session list and the account settings.

use apexssl_protocol::{
    Account, AccountUpdate, Ceremony, CeremonyFinish, Me, Page, Session, routes,
};
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::ceremony::{self, Purpose};
use super::{account, db_accent, db_theme, me, open_session, user_me, valid_name};
use crate::access::{self, ApiError, ApiPath, Body, Principal};
use crate::audit::{self, Entry};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::SESSION_START.path, post(start))
        .route(routes::SESSION_FINISH.path, post(finish))
        .route(routes::SESSION_GET.path, get(current).delete(sign_out))
        .route(routes::SESSIONS_LIST.path, get(list))
        .route(routes::SESSIONS_REVOKE.path, delete(revoke))
        .route(routes::ACCOUNT_UPDATE.path, patch(update_account))
}

async fn start(State(state): State<AppState>) -> Result<Json<Ceremony>, ApiError> {
    ceremony::start_sign_in(&state).await.map(Json)
}

async fn finish(State(state): State<AppState>, body: Body) -> Result<impl IntoResponse, ApiError> {
    let input: CeremonyFinish = body.json()?;
    let challenge = ceremony::take(&state, input.challenge_id, Purpose::SignIn).await?;
    let (user_id, passkey_id) =
        ceremony::finish_sign_in(&state, &challenge, input.credential).await?;
    let mut tx = state.db.begin().await?;
    let token = open_session(&mut tx, state.now(), user_id, passkey_id).await?;
    let me = user_me(&mut *tx, user_id).await?;
    tx.commit().await?;
    Ok((
        [(header::SET_COOKIE, state.identity.session_cookie(&token))],
        Json(me),
    ))
}

async fn current(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Me>, ApiError> {
    me(&state.db, &principal).await.map(Json)
}

async fn sign_out(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<impl IntoResponse, ApiError> {
    let user = principal.user()?;
    sqlx::query("DELETE FROM sessions WHERE id = ?")
        .bind(user.session_id)
        .execute(&state.db)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, state.identity.cleared_cookie())],
    ))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Page<Session>>, ApiError> {
    let user = principal.user()?;
    let rows: Vec<(Uuid, String, i64, i64, i64)> = sqlx::query_as(
        "SELECT s.id, k.name, s.created_at, s.last_seen_at, s.expires_at
         FROM sessions s JOIN passkeys k ON k.id = s.passkey_id
         WHERE s.user_id = ? AND s.expires_at > ? ORDER BY s.id",
    )
    .bind(user.id)
    .bind(state.now())
    .fetch_all(&state.db)
    .await?;
    let sessions = rows
        .into_iter()
        .map(
            |(id, passkey_name, created_at, last_seen_at, expires_at)| Session {
                id,
                passkey_name,
                created_at,
                last_seen_at,
                expires_at,
                current: id == user.session_id,
            },
        )
        .collect();
    Ok(Json(access::whole(sessions)))
}

async fn revoke(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(session_id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    let user = principal.user()?;
    let mut tx = state.db.begin().await?;
    let passkey_name: Option<String> = sqlx::query_scalar(
        "SELECT k.name FROM sessions s JOIN passkeys k ON k.id = s.passkey_id
         WHERE s.id = ? AND s.user_id = ?",
    )
    .bind(session_id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?;
    let passkey_name = passkey_name.ok_or_else(ApiError::not_found)?;
    sqlx::query("DELETE FROM sessions WHERE id = ?")
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("session.revoke", "session", Some(session_id), passkey_name);
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn update_account(
    State(state): State<AppState>,
    principal: Principal,
    body: Body,
) -> Result<Json<Account>, ApiError> {
    let user = principal.user()?;
    let input: AccountUpdate = body.json()?;
    let name = input
        .name
        .as_deref()
        .map(|name| valid_name("name", name))
        .transpose()?;

    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = account(&mut *tx, user.id).await?;
    sqlx::query(
        "UPDATE users SET name = coalesce(?, name), theme = coalesce(?, theme),
                          accent = coalesce(?, accent) WHERE id = ?",
    )
    .bind(&name)
    .bind(input.theme.map(db_theme))
    .bind(input.accent.map(db_accent))
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    let after = account(&mut *tx, user.id).await?;

    let (mut old, mut new) = (Map::new(), Map::new());
    let mut changed = |field: &str, was: Value, now: Value| {
        old.insert(field.to_owned(), was);
        new.insert(field.to_owned(), now);
    };
    if name.is_some() {
        changed("name", json!(before.name), json!(after.name));
    }
    if input.theme.is_some() {
        changed("theme", json!(before.theme), json!(after.theme));
    }
    if input.accent.is_some() {
        changed("accent", json!(before.accent), json!(after.accent));
    }
    let entry = Entry::instance("account.update", "user", Some(user.id), &after.name)
        .before(Value::Object(old))
        .after(Value::Object(new));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(Json(after))
}

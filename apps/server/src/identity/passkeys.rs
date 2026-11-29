//! The signed-in user's passkeys: list, add, rename, remove.

use apexssl_protocol::{Ceremony, Page, Passkey, PasskeyFinish, PasskeyRename, routes};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::json;
use sqlx::SqliteExecutor;
use uuid::Uuid;

use super::ceremony::{self, Context, Purpose, Registrant};
use super::valid_name;
use crate::access::{self, ApiError, ApiPath, Body, Principal};
use crate::audit::{self, Entry};
use crate::state::AppState;
use apexssl_protocol::ErrorCode;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::PASSKEYS_LIST.path, get(list))
        .route(routes::PASSKEYS_START.path, post(start))
        .route(routes::PASSKEYS_FINISH.path, post(finish))
        .route(routes::PASSKEYS_RENAME.path, patch(rename).delete(remove))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Page<Passkey>>, ApiError> {
    let user = principal.user()?;
    let rows: Vec<(Uuid, String, i64, Option<i64>)> = sqlx::query_as(
        "SELECT id, name, created_at, last_used_at FROM passkeys WHERE user_id = ? ORDER BY id",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await?;
    let passkeys = rows.into_iter().map(passkey).collect();
    Ok(Json(access::whole(passkeys)))
}

async fn start(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Ceremony>, ApiError> {
    let user = principal.user()?;
    let (email, name): (String, String) =
        sqlx::query_as("SELECT email, name FROM users WHERE id = ?")
            .bind(user.id)
            .fetch_one(&state.db)
            .await?;
    let registrant = Registrant {
        id: user.id,
        email: &email,
        name: &name,
    };
    ceremony::start_registration(&state, Purpose::AddPasskey, registrant, Context::default())
        .await
        .map(Json)
}

async fn finish(
    State(state): State<AppState>,
    principal: Principal,
    body: Body,
) -> Result<(StatusCode, Json<Passkey>), ApiError> {
    let user = principal.user()?;
    let input: PasskeyFinish = body.json()?;
    let name = valid_name("name", &input.name)?;
    let challenge = ceremony::take(&state, input.challenge_id, Purpose::AddPasskey).await?;
    if challenge.user_id != Some(user.id) {
        return Err(ApiError::passkey_failed());
    }
    let verified = ceremony::finish_registration(&state, &challenge, input.credential)?;
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let id = ceremony::insert_passkey(&mut tx, now, user.id, &name, &verified).await?;
    let entry = Entry::instance("passkey.add", "passkey", Some(id), &name);
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    let created = load(&mut *tx, user.id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn rename(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(passkey_id): ApiPath<Uuid>,
    body: Body,
) -> Result<Json<Passkey>, ApiError> {
    let user = principal.user()?;
    let input: PasskeyRename = body.json()?;
    let name = valid_name("name", &input.name)?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = load(&mut *tx, user.id, passkey_id).await?;
    sqlx::query("UPDATE passkeys SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(passkey_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("passkey.rename", "passkey", Some(passkey_id), &name)
        .before(json!({ "name": before.name }))
        .after(json!({ "name": name }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    let after = load(&mut *tx, user.id, passkey_id).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Removes a passkey and, through the cascade, the sessions it opened.
async fn remove(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(passkey_id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    let user = principal.user()?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let removed = load(&mut *tx, user.id, passkey_id).await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM passkeys WHERE user_id = ?")
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await?;
    if count <= 1 {
        return Err(ApiError::new(
            ErrorCode::LastPasskey,
            "add another passkey before removing this one",
        ));
    }
    sqlx::query("DELETE FROM passkeys WHERE id = ?")
        .bind(passkey_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("passkey.remove", "passkey", Some(passkey_id), &removed.name);
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// One of `user_id`'s passkeys, or 404.
async fn load(
    db: impl SqliteExecutor<'_>,
    user_id: Uuid,
    passkey_id: Uuid,
) -> Result<Passkey, ApiError> {
    let row: Option<(Uuid, String, i64, Option<i64>)> = sqlx::query_as(
        "SELECT id, name, created_at, last_used_at FROM passkeys WHERE id = ? AND user_id = ?",
    )
    .bind(passkey_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;
    row.map(passkey).ok_or_else(ApiError::not_found)
}

fn passkey((id, name, created_at, last_used_at): (Uuid, String, i64, Option<i64>)) -> Passkey {
    Passkey {
        id,
        name,
        created_at,
        last_used_at,
    }
}

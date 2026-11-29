//! Project API tokens: `apx_` and a 43-character secret, answered once and stored as a digest.
//! A token acts as editor or viewer in its project only.

use apexssl_protocol::{AccessRole, Page, Token, TokenCreate, TokenCreated, routes};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde_json::json;
use sqlx::AssertSqlSafe;
use sqlx::SqliteExecutor;
use uuid::Uuid;

use crate::access::{
    self, ApiError, ApiPath, Body, Principal, TOKEN_PREFIX, db_token_role, parse_token_role, secret,
};
use crate::audit::{self, Entry};
use crate::identity::valid_name;
use crate::state::AppState;

/// Characters of the secret kept to tell tokens apart, `apx_` included.
const PREFIX_CHARS: usize = 12;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::TOKENS_LIST.path, get(list).post(create))
        .route(routes::TOKENS_REVOKE.path, delete(revoke))
}

/// One token by id, or 404.
pub async fn load(db: impl SqliteExecutor<'_>, token_id: Uuid) -> Result<Token, ApiError> {
    let row: Option<Row> = sqlx::query_as(AssertSqlSafe(format!("{SELECT} WHERE t.id = ?")))
        .bind(token_id)
        .fetch_optional(db)
        .await?;
    row.ok_or_else(ApiError::not_found)?.into_token()
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<Json<Page<Token>>, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
        "{SELECT} WHERE t.project_id = ? ORDER BY t.id"
    )))
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;
    let tokens = rows
        .into_iter()
        .map(Row::into_token)
        .collect::<Result<_, _>>()?;
    Ok(Json(access::whole(tokens)))
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
    body: Body,
) -> Result<(StatusCode, Json<TokenCreated>), ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let user = principal.user()?;
    let input: TokenCreate = body.json()?;
    let name = valid_name("name", &input.name)?;
    let raw = secret::new_secret();
    let full = format!("{TOKEN_PREFIX}{raw}");
    let id = Uuid::now_v7();
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query(
        "INSERT INTO api_tokens (id, project_id, name, role, prefix, token_hash, created_by, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(project_id)
    .bind(&name)
    .bind(db_token_role(input.role))
    .bind(&full[..PREFIX_CHARS])
    .bind(secret::digest(&raw))
    .bind(user.id)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    let entry = Entry::project(project_id, "token.create", "token", Some(id), &name)
        .after(json!({ "name": name, "role": input.role }));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    let token = load(&mut *tx, id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(TokenCreated {
            token,
            secret: full,
        }),
    ))
}

/// Deletes the token. The audit log keeps its name.
async fn revoke(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath((project_id, token_id)): ApiPath<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let token = load(&mut *tx, token_id).await?;
    if token.project_id != project_id {
        return Err(ApiError::not_found());
    }
    sqlx::query("DELETE FROM api_tokens WHERE id = ?")
        .bind(token_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::project(
        project_id,
        "token.revoke",
        "token",
        Some(token_id),
        &token.name,
    )
    .before(json!({ "name": token.name, "role": token.role }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

const SELECT: &str = "SELECT t.id, t.project_id, t.name, t.role, t.prefix, u.name AS created_by,
                             t.created_at, t.last_used_at
                      FROM api_tokens t LEFT JOIN users u ON u.id = t.created_by";

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    project_id: Uuid,
    name: String,
    role: String,
    prefix: String,
    created_by: Option<String>,
    created_at: i64,
    last_used_at: Option<i64>,
}

impl Row {
    fn into_token(self) -> Result<Token, ApiError> {
        Ok(Token {
            id: self.id,
            project_id: self.project_id,
            name: self.name,
            role: parse_token_role(&self.role)?,
            prefix: self.prefix,
            created_by: self.created_by,
            created_at: self.created_at,
            last_used_at: self.last_used_at,
        })
    }
}

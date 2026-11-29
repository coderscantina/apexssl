//! The admin's view of users: list, read, grant or remove admin, remove.

use apexssl_protocol::{AdminUser, AdminUserUpdate, ErrorCode, Page, UserMembership, routes};
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::AssertSqlSafe;
use sqlx::{SqliteConnection, SqliteExecutor};
use uuid::Uuid;

use crate::access::{self, ApiError, ApiPath, Body, Paging, Principal, parse_role};
use crate::audit::{self, Entry};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::ADMIN_USERS_LIST.path, get(list))
        .route(
            routes::ADMIN_USERS_GET.path,
            get(read).patch(update).delete(remove),
        )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListQuery {
    q: Option<String>,
    limit: Option<u32>,
    cursor: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    uri: Uri,
) -> Result<Json<Page<AdminUser>>, ApiError> {
    principal.admin()?;
    let query: ListQuery = access::query(&uri)?;
    let paging: Paging<Uuid> = Paging::new("users", query.limit, query.cursor.as_deref())?;
    let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
        "{SELECT} WHERE (?1 IS NULL OR u.email LIKE ?1 ESCAPE '\\' OR u.name LIKE ?1 ESCAPE '\\')
           AND (?2 IS NULL OR u.id > ?2)
         ORDER BY u.id LIMIT ?3"
    )))
    .bind(query.q.as_deref().map(access::contains_pattern))
    .bind(paging.after)
    .bind(paging.fetch())
    .fetch_all(&state.db)
    .await?;
    let users = rows
        .into_iter()
        .map(Row::into_user)
        .collect::<Result<_, _>>()?;
    Ok(Json(paging.page(users, |user: &AdminUser| user.id)))
}

async fn read(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(user_id): ApiPath<Uuid>,
) -> Result<Json<AdminUser>, ApiError> {
    principal.admin()?;
    load(&state.db, user_id).await.map(Json)
}

async fn update(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(user_id): ApiPath<Uuid>,
    body: Body,
) -> Result<Json<AdminUser>, ApiError> {
    principal.admin()?;
    let input: AdminUserUpdate = body.json()?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = load(&mut *tx, user_id).await?;
    if before.is_admin && !input.is_admin {
        ensure_other_admin(&mut tx).await?;
    }
    sqlx::query("UPDATE users SET is_admin = ? WHERE id = ?")
        .bind(input.is_admin)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("user.update", "user", Some(user_id), &before.email)
        .before(json!({ "is_admin": before.is_admin }))
        .after(json!({ "is_admin": input.is_admin }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    let after = load(&mut *tx, user_id).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Removes a user with their sessions, passkeys, memberships and the invites they created.
async fn remove(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(user_id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    principal.admin()?;
    let now = state.now();
    let actor = principal.actor();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let user = load(&mut *tx, user_id).await?;
    if user.is_admin {
        ensure_other_admin(&mut tx).await?;
    }
    let sole_owner: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM memberships m
         WHERE m.user_id = ? AND m.role = 'owner'
           AND (SELECT count(*) FROM memberships o
                WHERE o.project_id = m.project_id AND o.role = 'owner') = 1
         LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    if sole_owner.is_some() {
        return Err(ApiError::new(
            ErrorCode::LastOwner,
            "this user is the only owner of a project: make someone else owner first",
        ));
    }
    for membership in &user.memberships {
        let entry = Entry::project(
            membership.project_id,
            "member.remove",
            "user",
            Some(user_id),
            &user.email,
        )
        .before(json!({ "role": membership.role }));
        audit::record(&mut tx, now, &actor, entry).await?;
    }
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("user.remove", "user", Some(user_id), &user.email)
        .before(json!({ "email": user.email, "name": user.name, "is_admin": user.is_admin }));
    audit::record(&mut tx, now, &actor, entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 409 `last_admin` unless another user is an admin.
async fn ensure_other_admin(conn: &mut SqliteConnection) -> Result<(), ApiError> {
    let admins: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE is_admin = 1")
        .fetch_one(conn)
        .await?;
    if admins <= 1 {
        return Err(ApiError::new(
            ErrorCode::LastAdmin,
            "the instance needs at least one admin",
        ));
    }
    Ok(())
}

async fn load(db: impl SqliteExecutor<'_>, user_id: Uuid) -> Result<AdminUser, ApiError> {
    let row: Option<Row> = sqlx::query_as(AssertSqlSafe(format!("{SELECT} WHERE u.id = ?")))
        .bind(user_id)
        .fetch_optional(db)
        .await?;
    row.ok_or_else(ApiError::not_found)?.into_user()
}

/// Memberships come as a JSON array, so a page of users is one query.
const SELECT: &str = "SELECT u.id, u.email, u.name, u.is_admin, u.created_at, u.last_seen_at,
       (SELECT count(*) FROM passkeys k WHERE k.user_id = u.id) AS passkey_count,
       (SELECT json_group_array(json_array(lower(hex(p.id)), p.name, m.role))
          FROM memberships m JOIN projects p ON p.id = m.project_id
          WHERE m.user_id = u.id) AS memberships
     FROM users u";

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    email: String,
    name: String,
    is_admin: bool,
    created_at: i64,
    last_seen_at: Option<i64>,
    passkey_count: i64,
    memberships: String,
}

impl Row {
    fn into_user(self) -> Result<AdminUser, ApiError> {
        let rows: Vec<(String, String, String)> =
            serde_json::from_str(&self.memberships).map_err(ApiError::internal)?;
        let mut memberships = rows
            .into_iter()
            .map(|(project_id, project_name, role)| {
                Ok(UserMembership {
                    project_id: Uuid::try_parse(&project_id).map_err(ApiError::internal)?,
                    project_name,
                    role: parse_role(&role)?,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        memberships.sort_by(|a, b| a.project_name.cmp(&b.project_name));
        Ok(AdminUser {
            id: self.id,
            email: self.email,
            name: self.name,
            is_admin: self.is_admin,
            created_at: self.created_at,
            last_seen_at: self.last_seen_at,
            passkey_count: self.passkey_count,
            memberships,
        })
    }
}

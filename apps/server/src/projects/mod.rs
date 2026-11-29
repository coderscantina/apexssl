//! Projects and their members. Members join through invites only, so there is no call that
//! adds one.

use apexssl_protocol::{
    AccessRole, AdminProject, ErrorCode, Member, MemberUpdate, Page, Project, ProjectName, Role,
    routes,
};
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::AssertSqlSafe;
use sqlx::{SqliteConnection, SqliteExecutor};
use uuid::Uuid;

use crate::access::{self, ApiError, ApiPath, Body, Paging, Principal, db_role, parse_role};
use crate::audit::{self, Entry};
use crate::identity::valid_name;
use crate::state::AppState;

/// SQL for the number of domains of project `p`. `0003_redirects.sql` (milestone 02) adds the
/// `domains` table; then this becomes `(SELECT count(*) FROM domains d WHERE d.project_id = p.id)`.
const DOMAIN_COUNT: &str = "0";
/// SQL for a JSON array of the domain names of project `p`, kept in the audit entry of a
/// deleted project. With `domains`: `(SELECT json_group_array(name) FROM domains d WHERE d.project_id = p.id)`.
const DOMAIN_NAMES: &str = "'[]'";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::PROJECTS_LIST.path, get(list).post(create))
        .route(
            routes::PROJECTS_GET.path,
            get(read).patch(rename).delete(remove),
        )
        .route(routes::MEMBERS_LIST.path, get(members))
        .route(
            routes::MEMBERS_UPDATE.path,
            patch(update_member).delete(remove_member),
        )
        .route(routes::ADMIN_PROJECTS_LIST.path, get(admin_list))
}

async fn list(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Page<Project>>, ApiError> {
    let select = format!(
        "SELECT p.id, p.name, p.created_at, {DOMAIN_COUNT} AS domain_count, ? AS role FROM projects p"
    );
    let rows: Vec<Row> = match &principal {
        Principal::Token(token) => {
            sqlx::query_as(AssertSqlSafe(format!("{select} WHERE p.id = ?")))
                .bind(access::db_token_role(token.role))
                .bind(token.project_id)
                .fetch_all(&state.db)
                .await?
        }
        Principal::User(user) if user.is_admin => {
            sqlx::query_as(AssertSqlSafe(format!("{select} ORDER BY p.name, p.id")))
                .bind(db_role(Role::Owner))
                .fetch_all(&state.db)
                .await?
        }
        Principal::User(user) => {
            sqlx::query_as(AssertSqlSafe(format!(
                "SELECT p.id, p.name, p.created_at, {DOMAIN_COUNT} AS domain_count, m.role
                 FROM projects p JOIN memberships m ON m.project_id = p.id
                 WHERE m.user_id = ? ORDER BY p.name, p.id"
            )))
            .bind(user.id)
            .fetch_all(&state.db)
            .await?
        }
    };
    let projects = rows
        .into_iter()
        .map(Row::into_project)
        .collect::<Result<_, _>>()?;
    Ok(Json(access::whole(projects)))
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    body: Body,
) -> Result<(StatusCode, Json<Project>), ApiError> {
    principal.admin()?;
    let input: ProjectName = body.json()?;
    let name = valid_name("name", &input.name)?;
    let id = Uuid::now_v7();
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, ?, ?)")
        .bind(id)
        .bind(&name)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("project.create", "project", Some(id), &name)
        .after(json!({ "name": name }));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    let project = load(&mut *tx, id, Role::Owner).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(project)))
}

async fn read(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<Json<Project>, ApiError> {
    let role = principal
        .require(&state.db, project_id, AccessRole::Viewer)
        .await?;
    load(&state.db, project_id, role).await.map(Json)
}

async fn rename(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
    body: Body,
) -> Result<Json<Project>, ApiError> {
    let role = principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let input: ProjectName = body.json()?;
    let name = valid_name("name", &input.name)?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = load(&mut *tx, project_id, role).await?;
    sqlx::query("UPDATE projects SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::project(
        project_id,
        "project.update",
        "project",
        Some(project_id),
        &name,
    )
    .before(json!({ "name": before.name }))
    .after(json!({ "name": name }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    let after = load(&mut *tx, project_id, role).await?;
    tx.commit().await?;
    Ok(Json(after))
}

/// Deletes the project with everything in it, its audit log included. The instance log keeps
/// its name and domain names.
async fn remove(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let row: Option<(String, String)> = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT p.name, {DOMAIN_NAMES} FROM projects p WHERE p.id = ?"
    )))
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (name, domains) = row.ok_or_else(ApiError::not_found)?;
    let domains: Vec<String> = serde_json::from_str(&domains).map_err(ApiError::internal)?;
    sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::instance("project.delete", "project", Some(project_id), &name)
        .before(json!({ "name": name, "domains": domains }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn members(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<Json<Page<Member>>, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let rows: Vec<MemberRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{MEMBER_SELECT} WHERE m.project_id = ? ORDER BY u.name, u.id"
    )))
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;
    let members = rows
        .into_iter()
        .map(MemberRow::into_member)
        .collect::<Result<_, _>>()?;
    Ok(Json(access::whole(members)))
}

async fn update_member(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath((project_id, user_id)): ApiPath<(Uuid, Uuid)>,
    body: Body,
) -> Result<Json<Member>, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let input: MemberUpdate = body.json()?;
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = member(&mut *tx, project_id, user_id).await?;
    if before.role == Role::Owner && input.role != Role::Owner {
        leave_owner(&mut tx, now, project_id, user_id).await?;
    }
    sqlx::query("UPDATE memberships SET role = ? WHERE project_id = ? AND user_id = ?")
        .bind(db_role(input.role))
        .bind(project_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::project(
        project_id,
        "member.update",
        "user",
        Some(user_id),
        &before.email,
    )
    .before(json!({ "role": before.role }))
    .after(json!({ "role": input.role }));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    let after = member(&mut *tx, project_id, user_id).await?;
    tx.commit().await?;
    Ok(Json(after))
}

async fn remove_member(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath((project_id, user_id)): ApiPath<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let before = member(&mut *tx, project_id, user_id).await?;
    if before.role == Role::Owner {
        leave_owner(&mut tx, now, project_id, user_id).await?;
    }
    sqlx::query("DELETE FROM memberships WHERE project_id = ? AND user_id = ?")
        .bind(project_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let entry = Entry::project(
        project_id,
        "member.remove",
        "user",
        Some(user_id),
        &before.email,
    )
    .before(json!({ "role": before.role }));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// An owner stops being one: refused with 409 `last_owner` when they are the only owner, and
/// their pending invites to the project are revoked, since only owners may invite.
async fn leave_owner(
    conn: &mut SqliteConnection,
    now: i64,
    project_id: Uuid,
    user_id: Uuid,
) -> Result<(), ApiError> {
    let owners: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM memberships WHERE project_id = ? AND role = 'owner'",
    )
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    if owners <= 1 {
        return Err(ApiError::new(
            ErrorCode::LastOwner,
            "a project needs at least one owner",
        ));
    }
    sqlx::query(
        "UPDATE invites SET revoked_at = ?1
         WHERE project_id = ?2 AND created_by = ?3
           AND used_at IS NULL AND revoked_at IS NULL AND expires_at > ?1",
    )
    .bind(now)
    .bind(project_id)
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdminQuery {
    q: Option<String>,
    limit: Option<u32>,
    cursor: Option<String>,
}

async fn admin_list(
    State(state): State<AppState>,
    principal: Principal,
    uri: Uri,
) -> Result<Json<Page<AdminProject>>, ApiError> {
    principal.admin()?;
    let query: AdminQuery = access::query(&uri)?;
    let paging = Paging::new(query.limit, query.cursor.as_deref())?;
    let rows: Vec<(Uuid, String, i64, i64, i64, String)> = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT p.id, p.name, p.created_at, {DOMAIN_COUNT},
                (SELECT count(*) FROM memberships m WHERE m.project_id = p.id),
                (SELECT json_group_array(o.name)
                   FROM (SELECT u.name FROM memberships m JOIN users u ON u.id = m.user_id
                         WHERE m.project_id = p.id AND m.role = 'owner' ORDER BY u.name) o)
         FROM projects p
         WHERE (?1 IS NULL OR p.name LIKE ?1 ESCAPE '\\') AND (?2 IS NULL OR p.id > ?2)
         ORDER BY p.id LIMIT ?3"
    )))
    .bind(query.q.as_deref().map(access::contains_pattern))
    .bind(paging.after)
    .bind(paging.fetch())
    .fetch_all(&state.db)
    .await?;
    let projects = rows
        .into_iter()
        .map(
            |(id, name, created_at, domain_count, member_count, owners)| {
                Ok(AdminProject {
                    id,
                    name,
                    created_at,
                    domain_count,
                    member_count,
                    owners: serde_json::from_str(&owners).map_err(ApiError::internal)?,
                })
            },
        )
        .collect::<Result<Vec<_>, ApiError>>()?;
    Ok(Json(paging.page(projects, |project| project.id)))
}

async fn load(db: impl SqliteExecutor<'_>, id: Uuid, role: Role) -> Result<Project, ApiError> {
    let row: Option<(String, i64, i64)> = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT p.name, p.created_at, {DOMAIN_COUNT} FROM projects p WHERE p.id = ?"
    )))
    .bind(id)
    .fetch_optional(db)
    .await?;
    let (name, created_at, domain_count) = row.ok_or_else(ApiError::not_found)?;
    Ok(Project {
        id,
        name,
        role,
        domain_count,
        created_at,
    })
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    name: String,
    created_at: i64,
    domain_count: i64,
    role: String,
}

impl Row {
    fn into_project(self) -> Result<Project, ApiError> {
        Ok(Project {
            id: self.id,
            name: self.name,
            role: parse_role(&self.role)?,
            domain_count: self.domain_count,
            created_at: self.created_at,
        })
    }
}

async fn member(
    db: impl SqliteExecutor<'_>,
    project_id: Uuid,
    user_id: Uuid,
) -> Result<Member, ApiError> {
    let row: Option<MemberRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{MEMBER_SELECT} WHERE m.project_id = ? AND m.user_id = ?"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;
    row.ok_or_else(ApiError::not_found)?.into_member()
}

const MEMBER_SELECT: &str = "SELECT u.id, u.email, u.name, m.role, m.created_at, u.last_seen_at,
       (SELECT count(*) FROM passkeys k WHERE k.user_id = u.id) AS passkey_count
     FROM memberships m JOIN users u ON u.id = m.user_id";

#[derive(sqlx::FromRow)]
struct MemberRow {
    id: Uuid,
    email: String,
    name: String,
    role: String,
    created_at: i64,
    last_seen_at: Option<i64>,
    passkey_count: i64,
}

impl MemberRow {
    fn into_member(self) -> Result<Member, ApiError> {
        Ok(Member {
            user_id: self.id,
            email: self.email,
            name: self.name,
            role: parse_role(&self.role)?,
            joined_at: self.created_at,
            last_seen_at: self.last_seen_at,
            passkey_count: self.passkey_count,
        })
    }
}

//! The audit log: [`record`] writes one entry inside the transaction of the write it records,
//! and the routes read it back, newest first.
//!
//! Every write route records an entry, except the ceremony `start` calls, sign-in, sign-out
//! and the link `lookup` calls. Bulk writes record one entry whose `after` summarizes them.
//! Secrets, tokens and passkey material never go into `before` or `after`.

use apexssl_protocol::{AccessRole, ActorKind, AuditActor, AuditEntry, AuditTarget, Page, routes};
use axum::extract::State;
use axum::http::Uri;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::Value;
use sqlx::AssertSqlSafe;
use sqlx::SqliteConnection;
use uuid::Uuid;

use crate::access::{self, ApiError, ApiPath, Paging, Principal};
use crate::state::AppState;

/// Who made a change.
#[derive(Debug, Clone)]
pub struct Actor {
    kind: ActorKind,
    id: Option<Uuid>,
    name: String,
}

impl Actor {
    pub fn new(kind: ActorKind, id: Option<Uuid>, name: &str) -> Self {
        Self {
            kind,
            id,
            name: name.to_owned(),
        }
    }

    /// A command on the host, such as `apexssl invite`.
    pub fn cli(command: &str) -> Self {
        Self::new(ActorKind::Cli, None, command)
    }

    /// The domain lifecycle worker.
    pub fn system() -> Self {
        Self::new(ActorKind::System, None, "lifecycle worker")
    }
}

/// One entry to [`record`]. Build it with [`Entry::project`] or [`Entry::instance`].
#[derive(Debug)]
pub struct Entry {
    project_id: Option<Uuid>,
    action: &'static str,
    target_kind: &'static str,
    target_id: Option<Uuid>,
    target_label: String,
    domain_id: Option<Uuid>,
    before: Option<Value>,
    after: Option<Value>,
}

impl Entry {
    /// An entry of `project_id`'s log, read by its owners.
    pub fn project(
        project_id: Uuid,
        action: &'static str,
        target_kind: &'static str,
        target_id: Option<Uuid>,
        target_label: impl Into<String>,
    ) -> Self {
        Self {
            project_id: Some(project_id),
            ..Self::instance(action, target_kind, target_id, target_label)
        }
    }

    /// An entry that belongs to no project, read by admins.
    pub fn instance(
        action: &'static str,
        target_kind: &'static str,
        target_id: Option<Uuid>,
        target_label: impl Into<String>,
    ) -> Self {
        Self {
            project_id: None,
            action,
            target_kind,
            target_id,
            target_label: target_label.into(),
            domain_id: None,
            before: None,
            after: None,
        }
    }

    /// Sets the domain the entry is about, so the project log can be filtered by it.
    pub fn domain(mut self, domain_id: Uuid) -> Self {
        self.domain_id = Some(domain_id);
        self
    }

    pub fn before(mut self, before: Value) -> Self {
        self.before = Some(before);
        self
    }

    pub fn after(mut self, after: Value) -> Self {
        self.after = Some(after);
        self
    }
}

/// Writes `entry`. Call it with the connection of the transaction that makes the change.
pub async fn record(
    conn: &mut SqliteConnection,
    at: i64,
    actor: &Actor,
    entry: Entry,
) -> Result<(), ApiError> {
    sqlx::query(
        "INSERT INTO audit_log (id, project_id, at, actor_kind, actor_id, actor_name, action,
                                target_kind, target_id, target_label, domain_id, before, after)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7())
    .bind(entry.project_id)
    .bind(at)
    .bind(actor_kind_name(actor.kind))
    .bind(actor.id)
    .bind(&actor.name)
    .bind(entry.action)
    .bind(entry.target_kind)
    .bind(entry.target_id)
    .bind(entry.target_label)
    .bind(entry.domain_id)
    .bind(entry.before.map(|value| value.to_string()))
    .bind(entry.after.map(|value| value.to_string()))
    .execute(conn)
    .await?;
    Ok(())
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::PROJECT_AUDIT.path, get(project_log))
        .route(routes::ADMIN_AUDIT.path, get(instance_log))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectQuery {
    domain_id: Option<Uuid>,
    limit: Option<u32>,
    cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InstanceQuery {
    limit: Option<u32>,
    cursor: Option<String>,
}

async fn project_log(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
    uri: Uri,
) -> Result<Json<Page<AuditEntry>>, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let query: ProjectQuery = access::query(&uri)?;
    let paging: Paging<Uuid> = Paging::new("audit", query.limit, query.cursor.as_deref())?;
    let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
        "{SELECT} WHERE project_id = ?1 AND (?2 IS NULL OR domain_id = ?2) AND (?3 IS NULL OR id < ?3)
         ORDER BY id DESC LIMIT ?4"
    )))
    .bind(project_id)
    .bind(query.domain_id)
    .bind(paging.after)
    .bind(paging.fetch())
    .fetch_all(&state.db)
    .await?;
    page(&paging, rows)
}

async fn instance_log(
    State(state): State<AppState>,
    principal: Principal,
    uri: Uri,
) -> Result<Json<Page<AuditEntry>>, ApiError> {
    principal.admin()?;
    let query: InstanceQuery = access::query(&uri)?;
    let paging: Paging<Uuid> = Paging::new("audit", query.limit, query.cursor.as_deref())?;
    let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
        "{SELECT} WHERE project_id IS NULL AND (?1 IS NULL OR id < ?1) ORDER BY id DESC LIMIT ?2"
    )))
    .bind(paging.after)
    .bind(paging.fetch())
    .fetch_all(&state.db)
    .await?;
    page(&paging, rows)
}

const SELECT: &str = "SELECT id, at, actor_kind, actor_id, actor_name, action, target_kind,
                             target_id, target_label, before, after FROM audit_log";

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    at: i64,
    actor_kind: String,
    actor_id: Option<Uuid>,
    actor_name: String,
    action: String,
    target_kind: String,
    target_id: Option<Uuid>,
    target_label: String,
    before: Option<String>,
    after: Option<String>,
}

fn page(paging: &Paging<Uuid>, rows: Vec<Row>) -> Result<Json<Page<AuditEntry>>, ApiError> {
    let entries = rows
        .into_iter()
        .map(|row| {
            Ok(AuditEntry {
                id: row.id,
                at: row.at,
                actor: AuditActor {
                    kind: parse_actor_kind(&row.actor_kind)?,
                    id: row.actor_id,
                    name: row.actor_name,
                },
                action: row.action,
                target: AuditTarget {
                    kind: row.target_kind,
                    id: row.target_id,
                    label: row.target_label,
                },
                before: row.before.as_deref().map(parse_json).transpose()?,
                after: row.after.as_deref().map(parse_json).transpose()?,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    Ok(Json(paging.page(entries, |entry| entry.id)))
}

fn parse_json(text: &str) -> Result<Value, ApiError> {
    serde_json::from_str(text).map_err(ApiError::internal)
}

fn actor_kind_name(kind: ActorKind) -> &'static str {
    match kind {
        ActorKind::User => "user",
        ActorKind::Token => "token",
        ActorKind::Cli => "cli",
        ActorKind::System => "system",
    }
}

fn parse_actor_kind(text: &str) -> Result<ActorKind, ApiError> {
    match text {
        "user" => Ok(ActorKind::User),
        "token" => Ok(ActorKind::Token),
        "cli" => Ok(ActorKind::Cli),
        "system" => Ok(ActorKind::System),
        other => Err(ApiError::internal(format!("unknown actor kind {other:?}"))),
    }
}

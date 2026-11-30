//! Invite and recovery links. A link is `<public URL>/invite#<token>` or `/recover#<token>`:
//! the token stays in the fragment, reaches the server only in request bodies, and is stored
//! as a digest. A link is used up by `finish` or `accept`, never by `lookup` or `start`.

use apexssl_protocol::{
    AccessRole, AdminInviteCreate, Ceremony, ErrorCode, Invite, InviteAccepted, InviteCreated,
    InvitePreview, InviteStart, LinkCreated, LinkFinish, LinkToken, Me, Page, ProjectInviteCreate,
    ProjectInviteRole, RecoveryPreview, routes,
};
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;
use sqlx::AssertSqlSafe;
use sqlx::{SqliteConnection, SqliteExecutor};
use uuid::Uuid;

use super::ceremony::{self, Context, Purpose, Registrant};
use super::{open_session, user_me, valid_email, valid_name};
use crate::access::{self, ApiError, ApiPath, Body, Principal, db_role, secret};
use crate::audit::{self, Actor, Entry};
use crate::state::AppState;
use apexssl_protocol::ActorKind;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            routes::PROJECT_INVITES_LIST.path,
            get(project_list).post(project_create),
        )
        .route(routes::PROJECT_INVITES_REVOKE.path, delete(project_revoke))
        .route(
            routes::ADMIN_INVITES_LIST.path,
            get(admin_list).post(admin_create),
        )
        .route(routes::ADMIN_INVITES_REVOKE.path, delete(admin_revoke))
        .route(routes::INVITES_LOOKUP.path, post(invite_lookup))
        .route(routes::INVITES_START.path, post(invite_start))
        .route(routes::INVITES_FINISH.path, post(invite_finish))
        .route(routes::INVITES_ACCEPT.path, post(invite_accept))
        .route(routes::ADMIN_RECOVERY_LINK.path, post(recovery_create))
        .route(routes::RECOVERY_LOOKUP.path, post(recovery_lookup))
        .route(routes::RECOVERY_START.path, post(recovery_start))
        .route(routes::RECOVERY_FINISH.path, post(recovery_finish))
}

/// Prints the first-admin link of `apexssl invite --admin`.
pub async fn create_admin_invite(state: &AppState) -> anyhow::Result<InviteCreated> {
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let created = insert_invite(&mut tx, state, None, AccessRole::Admin, None, None).await?;
    let entry = invite_entry("invite.create", None, &created.invite)
        .after(json!({ "role": "admin", "email": created.invite.email }));
    audit::record(&mut tx, state.now(), &Actor::cli("apexssl invite"), entry).await?;
    tx.commit().await?;
    Ok(created)
}

/// The link of `apexssl recover <email>`, replacing the user's unused one.
pub async fn create_recovery_link(state: &AppState, email: &str) -> anyhow::Result<LinkCreated> {
    let email = valid_email("email", email)?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let user_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
        .bind(&email)
        .fetch_optional(&mut *tx)
        .await?;
    let user_id = user_id.ok_or_else(|| anyhow::anyhow!("no user has the email {email}"))?;
    let link = insert_recovery_link(
        &mut tx,
        state,
        user_id,
        None,
        &Actor::cli("apexssl recover"),
    )
    .await?;
    tx.commit().await?;
    Ok(link)
}

async fn project_list(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
) -> Result<Json<Page<Invite>>, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    pending(&state, Some(project_id)).await
}

async fn admin_list(
    State(state): State<AppState>,
    principal: Principal,
) -> Result<Json<Page<Invite>>, ApiError> {
    principal.admin()?;
    pending(&state, None).await
}

async fn pending(
    state: &AppState,
    project_id: Option<Uuid>,
) -> Result<Json<Page<Invite>>, ApiError> {
    let rows: Vec<InviteRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{INVITE_SELECT} WHERE i.project_id IS ? AND {PENDING} ORDER BY i.id"
    )))
    .bind(project_id)
    .bind(state.now())
    .fetch_all(&state.db)
    .await?;
    let invites = rows
        .into_iter()
        .map(InviteRow::into_invite)
        .collect::<Result<_, _>>()?;
    Ok(Json(access::whole(invites)))
}

async fn project_create(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(project_id): ApiPath<Uuid>,
    body: Body,
) -> Result<(StatusCode, Json<InviteCreated>), ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let user = principal.user()?;
    let input: ProjectInviteCreate = body.json()?;
    let email = input
        .email
        .as_deref()
        .map(|email| valid_email("email", email))
        .transpose()?;
    let role = match input.role {
        ProjectInviteRole::Owner => AccessRole::Owner,
        ProjectInviteRole::Manager => AccessRole::Manager,
        ProjectInviteRole::Editor => AccessRole::Editor,
        ProjectInviteRole::Viewer => AccessRole::Viewer,
    };
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let created = insert_invite(
        &mut tx,
        &state,
        Some(project_id),
        role,
        email,
        Some(user.id),
    )
    .await?;
    let entry = invite_entry("invite.create", Some(project_id), &created.invite)
        .after(json!({ "role": role, "email": created.invite.email }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn admin_create(
    State(state): State<AppState>,
    principal: Principal,
    body: Body,
) -> Result<(StatusCode, Json<InviteCreated>), ApiError> {
    let user = principal.admin()?;
    let input: AdminInviteCreate = body.json()?;
    let email = input
        .email
        .as_deref()
        .map(|email| valid_email("email", email))
        .transpose()?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let created = insert_invite(
        &mut tx,
        &state,
        None,
        AccessRole::Admin,
        email,
        Some(user.id),
    )
    .await?;
    let entry = invite_entry("invite.create", None, &created.invite)
        .after(json!({ "role": "admin", "email": created.invite.email }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn project_revoke(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath((project_id, invite_id)): ApiPath<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    revoke(&state, &principal, Some(project_id), invite_id).await
}

async fn admin_revoke(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(invite_id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    principal.admin()?;
    revoke(&state, &principal, None, invite_id).await
}

/// Revokes a pending invite. Used, revoked and expired ones answer 404.
async fn revoke(
    state: &AppState,
    principal: &Principal,
    project_id: Option<Uuid>,
    invite_id: Uuid,
) -> Result<StatusCode, ApiError> {
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let row: Option<InviteRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{INVITE_SELECT} WHERE i.id = ? AND i.project_id IS ? AND {PENDING}"
    )))
    .bind(invite_id)
    .bind(project_id)
    .bind(now)
    .fetch_optional(&mut *tx)
    .await?;
    let invite = row.ok_or_else(ApiError::not_found)?.into_invite()?;
    sqlx::query("UPDATE invites SET revoked_at = ? WHERE id = ?")
        .bind(now)
        .bind(invite_id)
        .execute(&mut *tx)
        .await?;
    let entry = invite_entry("invite.revoke", project_id, &invite)
        .before(json!({ "role": invite.role, "email": invite.email }));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn invite_lookup(
    State(state): State<AppState>,
    body: Body,
) -> Result<Json<InvitePreview>, ApiError> {
    let input: LinkToken = body.json()?;
    let link = invite_link(&state.db, &input.token).await?;
    link.usable(state.now())?;
    Ok(Json(InvitePreview {
        role: parse_access_role(&link.role)?,
        project_name: link.project_name,
        invited_by: link.invited_by,
        email: link.email,
        expires_at: link.expires_at,
    }))
}

async fn invite_start(
    State(state): State<AppState>,
    body: Body,
) -> Result<Json<Ceremony>, ApiError> {
    let input: InviteStart = body.json()?;
    let email = valid_email("email", &input.email)?;
    let name = valid_name("name", &input.name)?;
    let link = invite_link(&state.db, &input.token).await?;
    link.usable(state.now())?;
    ensure_email_free(&state.db, &email).await?;
    // The new user's id is fixed here, because the authenticator keeps it as the user handle.
    let registrant = Registrant {
        id: Uuid::now_v7(),
        email: &email,
        name: &name,
    };
    let context = Context {
        email: Some(email.clone()),
        name: Some(name.clone()),
        invite_id: Some(link.id),
        recovery_link_id: None,
    };
    ceremony::start_registration(&state, Purpose::Invite, registrant, context)
        .await
        .map(Json)
}

/// Creates the invited user with their passkey, role and session, and uses up the invite.
async fn invite_finish(
    State(state): State<AppState>,
    body: Body,
) -> Result<impl IntoResponse, ApiError> {
    let input: LinkFinish = body.json()?;
    let passkey_name = valid_name("passkey_name", &input.passkey_name)?;
    let challenge = ceremony::take(&state, input.challenge_id, Purpose::Invite).await?;
    let verified = ceremony::finish_registration(&state, &challenge, input.credential)?;
    let (Some(user_id), Some(email), Some(name), Some(invite_id)) = (
        challenge.user_id,
        challenge.email.as_deref(),
        challenge.name.as_deref(),
        challenge.invite_id,
    ) else {
        return Err(ApiError::internal("an invite challenge without its user"));
    };

    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let link: Option<InviteLink> =
        sqlx::query_as(AssertSqlSafe(format!("{LINK_SELECT} WHERE i.id = ?")))
            .bind(invite_id)
            .fetch_optional(&mut *tx)
            .await?;
    let link = link.ok_or_else(ApiError::not_found)?;
    link.usable(now)?;
    ensure_email_free(&mut *tx, email).await?;
    let is_admin = link.project_id.is_none();
    sqlx::query("INSERT INTO users (id, email, name, is_admin, created_at) VALUES (?, ?, ?, ?, ?)")
        .bind(user_id)
        .bind(email)
        .bind(name)
        .bind(is_admin)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    let passkey_id =
        ceremony::insert_passkey(&mut tx, now, user_id, &passkey_name, &verified).await?;
    let actor = Actor::new(ActorKind::User, Some(user_id), name);
    let entry = Entry::instance("user.create", "user", Some(user_id), email)
        .after(json!({ "email": email, "name": name, "is_admin": is_admin }));
    audit::record(&mut tx, now, &actor, entry).await?;
    if let Some(project_id) = link.project_id {
        join(&mut tx, now, &actor, project_id, user_id, email, &link.role).await?;
    }
    use_invite(&mut tx, now, invite_id, user_id).await?;
    let token = open_session(&mut tx, now, user_id, passkey_id).await?;
    let me = user_me(&mut *tx, user_id).await?;
    tx.commit().await?;
    Ok(signed_in(&state, &token, me))
}

/// Gives the signed-in user the invite's role.
async fn invite_accept(
    State(state): State<AppState>,
    principal: Principal,
    body: Body,
) -> Result<Json<InviteAccepted>, ApiError> {
    let user = principal.user()?;
    let input: LinkToken = body.json()?;
    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let link = invite_link(&mut *tx, &input.token).await?;
    link.usable(now)?;
    let (email, is_admin): (String, bool) =
        sqlx::query_as("SELECT email, is_admin FROM users WHERE id = ?")
            .bind(user.id)
            .fetch_one(&mut *tx)
            .await?;
    let actor = principal.actor();
    match link.project_id {
        Some(project_id) => {
            let member: Option<i64> = sqlx::query_scalar(
                "SELECT 1 FROM memberships WHERE project_id = ? AND user_id = ?",
            )
            .bind(project_id)
            .bind(user.id)
            .fetch_optional(&mut *tx)
            .await?;
            if member.is_some() {
                return Err(already_member());
            }
            join(
                &mut tx, now, &actor, project_id, user.id, &email, &link.role,
            )
            .await?;
        }
        None => {
            if is_admin {
                return Err(already_member());
            }
            sqlx::query("UPDATE users SET is_admin = 1 WHERE id = ?")
                .bind(user.id)
                .execute(&mut *tx)
                .await?;
            let entry = Entry::instance("user.update", "user", Some(user.id), &email)
                .before(json!({ "is_admin": false }))
                .after(json!({ "is_admin": true }));
            audit::record(&mut tx, now, &actor, entry).await?;
        }
    }
    use_invite(&mut tx, now, link.id, user.id).await?;
    tx.commit().await?;
    Ok(Json(InviteAccepted {
        project_id: link.project_id,
    }))
}

async fn recovery_create(
    State(state): State<AppState>,
    principal: Principal,
    ApiPath(user_id): ApiPath<Uuid>,
) -> Result<(StatusCode, Json<LinkCreated>), ApiError> {
    let admin = principal.admin()?;
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let exists: Option<i64> = sqlx::query_scalar("SELECT 1 FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
    exists.ok_or_else(ApiError::not_found)?;
    let link =
        insert_recovery_link(&mut tx, &state, user_id, Some(admin.id), &principal.actor()).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(link)))
}

async fn recovery_lookup(
    State(state): State<AppState>,
    body: Body,
) -> Result<Json<RecoveryPreview>, ApiError> {
    let input: LinkToken = body.json()?;
    let link = recovery_link(&state.db, &input.token).await?;
    link.usable(state.now())?;
    Ok(Json(RecoveryPreview {
        email: link.email,
        name: link.name,
        expires_at: link.expires_at,
    }))
}

async fn recovery_start(
    State(state): State<AppState>,
    body: Body,
) -> Result<Json<Ceremony>, ApiError> {
    let input: LinkToken = body.json()?;
    let link = recovery_link(&state.db, &input.token).await?;
    link.usable(state.now())?;
    let registrant = Registrant {
        id: link.user_id,
        email: &link.email,
        name: &link.name,
    };
    let context = Context {
        recovery_link_id: Some(link.id),
        ..Context::default()
    };
    ceremony::start_registration(&state, Purpose::Recovery, registrant, context)
        .await
        .map(Json)
}

/// Adds the passkey and opens a session. Removes no passkey and ends no session.
async fn recovery_finish(
    State(state): State<AppState>,
    body: Body,
) -> Result<impl IntoResponse, ApiError> {
    let input: LinkFinish = body.json()?;
    let passkey_name = valid_name("passkey_name", &input.passkey_name)?;
    let challenge = ceremony::take(&state, input.challenge_id, Purpose::Recovery).await?;
    let verified = ceremony::finish_registration(&state, &challenge, input.credential)?;

    let now = state.now();
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let link: Option<RecoveryLink> =
        sqlx::query_as(AssertSqlSafe(format!("{RECOVERY_SELECT} WHERE r.id = ?")))
            .bind(challenge.recovery_link_id)
            .fetch_optional(&mut *tx)
            .await?;
    let link = link
        .filter(|link| Some(link.user_id) == challenge.user_id)
        .ok_or_else(ApiError::not_found)?;
    link.usable(now)?;
    let passkey_id =
        ceremony::insert_passkey(&mut tx, now, link.user_id, &passkey_name, &verified).await?;
    sqlx::query("UPDATE recovery_links SET used_at = ? WHERE id = ?")
        .bind(now)
        .bind(link.id)
        .execute(&mut *tx)
        .await?;
    let actor = Actor::new(ActorKind::User, Some(link.user_id), &link.name);
    let entry = Entry::instance("passkey.add", "passkey", Some(passkey_id), &passkey_name)
        .after(json!({ "name": passkey_name, "via": "recovery" }));
    audit::record(&mut tx, now, &actor, entry).await?;
    let token = open_session(&mut tx, now, link.user_id, passkey_id).await?;
    let me = user_me(&mut *tx, link.user_id).await?;
    tx.commit().await?;
    Ok(signed_in(&state, &token, me))
}

fn signed_in(state: &AppState, token: &str, me: Me) -> impl IntoResponse + use<> {
    (
        StatusCode::CREATED,
        [(header::SET_COOKIE, state.identity.session_cookie(token))],
        Json(me),
    )
}

async fn insert_invite(
    conn: &mut SqliteConnection,
    state: &AppState,
    project_id: Option<Uuid>,
    role: AccessRole,
    email: Option<String>,
    created_by: Option<Uuid>,
) -> Result<InviteCreated, ApiError> {
    let now = state.now();
    let id = Uuid::now_v7();
    let token = secret::new_secret();
    sqlx::query(
        "INSERT INTO invites (id, token_hash, project_id, role, email, created_by, created_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(secret::digest(&token))
    .bind(project_id)
    .bind(db_access_role(role))
    .bind(email)
    .bind(created_by)
    .bind(now)
    .bind(now + state.identity.invite_ttl_ms)
    .execute(&mut *conn)
    .await?;
    let row: InviteRow = sqlx::query_as(AssertSqlSafe(format!("{INVITE_SELECT} WHERE i.id = ?")))
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(InviteCreated {
        invite: row.into_invite()?,
        url: format!("{}/invite#{token}", state.identity.origin),
    })
}

async fn insert_recovery_link(
    conn: &mut SqliteConnection,
    state: &AppState,
    user_id: Uuid,
    created_by: Option<Uuid>,
    actor: &Actor,
) -> Result<LinkCreated, ApiError> {
    let now = state.now();
    let expires_at = now + state.identity.recovery_ttl_ms;
    let token = secret::new_secret();
    sqlx::query("DELETE FROM recovery_links WHERE user_id = ? AND used_at IS NULL")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO recovery_links (id, token_hash, user_id, created_by, created_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7())
    .bind(secret::digest(&token))
    .bind(user_id)
    .bind(created_by)
    .bind(now)
    .bind(expires_at)
    .execute(&mut *conn)
    .await?;
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    let entry = Entry::instance("user.recovery_link", "user", Some(user_id), email)
        .after(json!({ "expires_at": expires_at }));
    audit::record(conn, now, actor, entry).await?;
    Ok(LinkCreated {
        url: format!("{}/recover#{token}", state.identity.origin),
        expires_at,
    })
}

async fn join(
    conn: &mut SqliteConnection,
    now: i64,
    actor: &Actor,
    project_id: Uuid,
    user_id: Uuid,
    email: &str,
    role: &str,
) -> Result<(), ApiError> {
    let role = access::parse_role(role)?;
    sqlx::query(
        "INSERT INTO memberships (project_id, user_id, role, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(db_role(role))
    .bind(now)
    .execute(&mut *conn)
    .await?;
    let entry = Entry::project(project_id, "member.join", "user", Some(user_id), email)
        .after(json!({ "role": role }));
    audit::record(conn, now, actor, entry).await
}

async fn use_invite(
    conn: &mut SqliteConnection,
    now: i64,
    invite_id: Uuid,
    user_id: Uuid,
) -> Result<(), ApiError> {
    sqlx::query("UPDATE invites SET used_at = ?, used_by = ? WHERE id = ?")
        .bind(now)
        .bind(user_id)
        .bind(invite_id)
        .execute(conn)
        .await?;
    Ok(())
}

async fn ensure_email_free(db: impl SqliteExecutor<'_>, email: &str) -> Result<(), ApiError> {
    let taken: Option<i64> = sqlx::query_scalar("SELECT 1 FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(db)
        .await?;
    match taken {
        Some(_) => Err(ApiError::new(
            ErrorCode::EmailTaken,
            "this email has an account: sign in and accept the invite instead",
        )
        .with_field("email")),
        None => Ok(()),
    }
}

fn already_member() -> ApiError {
    ApiError::new(ErrorCode::AlreadyMember, "you already have this role")
}

fn invite_entry(action: &'static str, project_id: Option<Uuid>, invite: &Invite) -> Entry {
    let label = invite
        .email
        .clone()
        .unwrap_or_else(|| db_access_role(invite.role).to_owned());
    match project_id {
        Some(project_id) => Entry::project(project_id, action, "invite", Some(invite.id), label),
        None => Entry::instance(action, "invite", Some(invite.id), label),
    }
}

/// An invite that is not used, revoked or expired. Binds the current time.
const PENDING: &str = "i.used_at IS NULL AND i.revoked_at IS NULL AND i.expires_at > ?";

const INVITE_SELECT: &str = "SELECT i.id, i.project_id, i.role, i.email, u.name AS created_by,
                                    i.created_at, i.expires_at
                             FROM invites i LEFT JOIN users u ON u.id = i.created_by";

#[derive(sqlx::FromRow)]
struct InviteRow {
    id: Uuid,
    project_id: Option<Uuid>,
    role: String,
    email: Option<String>,
    created_by: Option<String>,
    created_at: i64,
    expires_at: i64,
}

impl InviteRow {
    fn into_invite(self) -> Result<Invite, ApiError> {
        Ok(Invite {
            id: self.id,
            project_id: self.project_id,
            role: parse_access_role(&self.role)?,
            email: self.email,
            created_by: self.created_by,
            created_at: self.created_at,
            expires_at: self.expires_at,
        })
    }
}

const LINK_SELECT: &str = "SELECT i.id, i.project_id, i.role, i.email, i.expires_at, i.used_at,
                                  i.revoked_at, p.name AS project_name, u.name AS invited_by
                           FROM invites i
                           LEFT JOIN projects p ON p.id = i.project_id
                           LEFT JOIN users u ON u.id = i.created_by";

#[derive(sqlx::FromRow)]
struct InviteLink {
    id: Uuid,
    project_id: Option<Uuid>,
    role: String,
    email: Option<String>,
    expires_at: i64,
    used_at: Option<i64>,
    revoked_at: Option<i64>,
    project_name: Option<String>,
    invited_by: Option<String>,
}

impl InviteLink {
    fn usable(&self, now: i64) -> Result<(), ApiError> {
        link_usable(self.used_at, self.revoked_at, self.expires_at, now)
    }
}

/// The invite of a link token: 404 when no invite has it.
async fn invite_link(db: impl SqliteExecutor<'_>, token: &str) -> Result<InviteLink, ApiError> {
    if !secret::well_formed(token) {
        return Err(ApiError::not_found());
    }
    let link: Option<InviteLink> = sqlx::query_as(AssertSqlSafe(format!(
        "{LINK_SELECT} WHERE i.token_hash = ?"
    )))
    .bind(secret::digest(token))
    .fetch_optional(db)
    .await?;
    link.ok_or_else(ApiError::not_found)
}

const RECOVERY_SELECT: &str = "SELECT r.id, r.user_id, r.expires_at, r.used_at, u.email, u.name
                               FROM recovery_links r JOIN users u ON u.id = r.user_id";

#[derive(sqlx::FromRow)]
struct RecoveryLink {
    id: Uuid,
    user_id: Uuid,
    expires_at: i64,
    used_at: Option<i64>,
    email: String,
    name: String,
}

impl RecoveryLink {
    fn usable(&self, now: i64) -> Result<(), ApiError> {
        link_usable(self.used_at, None, self.expires_at, now)
    }
}

async fn recovery_link(db: impl SqliteExecutor<'_>, token: &str) -> Result<RecoveryLink, ApiError> {
    if !secret::well_formed(token) {
        return Err(ApiError::not_found());
    }
    let link: Option<RecoveryLink> = sqlx::query_as(AssertSqlSafe(format!(
        "{RECOVERY_SELECT} WHERE r.token_hash = ?"
    )))
    .bind(secret::digest(token))
    .fetch_optional(db)
    .await?;
    link.ok_or_else(ApiError::not_found)
}

/// 410 for a link that no longer works, naming why: used, then revoked, then expired.
fn link_usable(
    used_at: Option<i64>,
    revoked_at: Option<i64>,
    expires_at: i64,
    now: i64,
) -> Result<(), ApiError> {
    if used_at.is_some() {
        Err(ApiError::new(
            ErrorCode::LinkUsed,
            "this link was already used",
        ))
    } else if revoked_at.is_some() {
        Err(ApiError::new(
            ErrorCode::LinkRevoked,
            "this invite was revoked",
        ))
    } else if expires_at <= now {
        Err(ApiError::new(ErrorCode::LinkExpired, "this link expired"))
    } else {
        Ok(())
    }
}

fn db_access_role(role: AccessRole) -> &'static str {
    match role {
        AccessRole::Owner => "owner",
        AccessRole::Manager => "manager",
        AccessRole::Editor => "editor",
        AccessRole::Viewer => "viewer",
        AccessRole::Admin => "admin",
    }
}

fn parse_access_role(text: &str) -> Result<AccessRole, ApiError> {
    match text {
        "admin" => Ok(AccessRole::Admin),
        role => access::parse_role(role).map(AccessRole::from),
    }
}

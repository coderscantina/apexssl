//! Routes for domains, the URL tester and transfers (`docs/contracts/api.md#domains`).

use std::collections::HashMap;

use apexssl_engine::{
    DomainRecord, Matched, Outcome, Request, RuleKind, clean_domain, validate_domain,
};
use apexssl_protocol::{
    AccessRole, DomainCreate, DomainMove, DomainOrTransfer, DomainState, DomainSummary,
    DomainUpdate, ErrorCode, Page, TestMatch, TestRequest, TestResult, Transfer, routes,
};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;
use sqlx::SqliteConnection;
use uuid::Uuid;

use crate::access::{ApiError, Principal};
use crate::audit::{self, Actor, Entry};
use crate::domains::{lifecycle, name, settings, view};
use crate::redirects::authz;
use crate::redirects::query::Paging;
use crate::redirects::{RequestBody, parse_id, store};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::DOMAINS_LIST.path, get(list_all))
        .route(
            routes::PROJECT_DOMAINS_LIST.path,
            get(list_project).post(create),
        )
        .route(
            routes::DOMAINS_GET.path,
            get(get_one).patch(update).delete(remove),
        )
        .route(routes::DOMAINS_CHECK.path, post(check))
        .route(routes::DOMAINS_MOVE.path, post(move_to))
        .route(routes::DOMAINS_TEST.path, post(test))
        .route(routes::TRANSFERS_LIST.path, get(transfers))
        .route(routes::TRANSFERS_CHECK.path, post(check_transfer))
        .route(routes::TRANSFERS_CANCEL.path, delete(cancel_transfer))
        .route(
            routes::ADMIN_SETTINGS_GET.path,
            get(settings::get).patch(settings::update),
        )
}

type Params = Query<HashMap<String, String>>;

async fn list_all(
    State(state): State<AppState>,
    principal: Principal,
    Query(query): Params,
) -> Result<Json<Page<DomainSummary>>, ApiError> {
    let visible = authz::visible_projects(&state, &principal).await?;
    list(&state, None, visible.as_deref(), &query).await
}

async fn list_project(
    State(state): State<AppState>,
    principal: Principal,
    Path(project_id): Path<String>,
    Query(query): Params,
) -> Result<Json<Page<DomainSummary>>, ApiError> {
    let project_id = parse_id(&project_id)?;
    principal
        .require(&state.db, project_id, AccessRole::Viewer)
        .await?;
    list(&state, Some(project_id), None, &query).await
}

async fn list(
    state: &AppState,
    project: Option<Uuid>,
    visible: Option<&[Uuid]>,
    query: &HashMap<String, String>,
) -> Result<Json<Page<DomainSummary>>, ApiError> {
    let domain_state = query
        .get("state")
        .map(|name| {
            DomainState::from_name(name).ok_or_else(|| ApiError::bad_request("unknown state"))
        })
        .transpose()?;
    let filter = view::Filter {
        project,
        visible,
        q: query.get("q").map(String::as_str),
        state: domain_state,
    };
    let (items, next_cursor) = view::list(state, filter, Paging::from_query(query)?).await?;
    Ok(Json(Page { items, next_cursor }))
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    Path(project_id): Path<String>,
    body: RequestBody,
) -> Result<(StatusCode, Json<DomainOrTransfer>), ApiError> {
    let project_id = parse_id(&project_id)?;
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let input: DomainCreate = body.json()?;
    let name =
        name::clean(&input.name).ok_or_else(|| ApiError::validation("name", "not a hostname"))?;
    if is_admin_host(&state.config.public_url, &name) {
        return Err(ApiError::validation("name", ADMIN_HOST_REFUSED));
    }

    let mut tx = store::begin_write(&state.db).await?;
    let holder: Option<(Uuid, Uuid)> =
        sqlx::query_as("SELECT id, project_id FROM domains WHERE name = ?")
            .bind(&name)
            .fetch_optional(&mut *tx)
            .await?;
    if let Some((domain_id, holder)) = holder {
        let transfer = start_transfer(
            &state, &mut tx, &principal, project_id, domain_id, holder, &name,
        )
        .await?;
        tx.commit().await?;
        state.lifecycle.wake();
        let transfer = view::incoming_transfer(&state, project_id, transfer)
            .await?
            .ok_or_else(ApiError::not_found)?;
        return Ok((
            StatusCode::CREATED,
            Json(DomainOrTransfer {
                domain: None,
                transfer: Some(transfer),
            }),
        ));
    }

    let include_www = input.include_www.unwrap_or(true);
    if www_conflict(&mut tx, &name, include_www, None).await? {
        return Err(conflict_error());
    }
    let mut record = DomainRecord {
        id: Uuid::now_v7(),
        name,
        include_www,
        default_target: input.default_target,
        default_status: input.default_status.unwrap_or(301),
        default_keep_path: input.default_keep_path.unwrap_or(false),
        default_keep_query: input.default_keep_query.unwrap_or(false),
        rules: Vec::new(),
    };
    checked(&mut record)?;
    let now = state.now();
    insert(
        &mut tx,
        project_id,
        &record,
        user_id(&principal),
        &principal.actor(),
        now,
    )
    .await?;
    tx.commit().await?;
    state.live.refresh(&state.db, record.id).await?;
    state.lifecycle.wake();
    let domain = view::existing(&state, record.id).await?;
    Ok((
        StatusCode::CREATED,
        Json(DomainOrTransfer {
            domain: Some(domain),
            transfer: None,
        }),
    ))
}

/// Inserts a new domain record without rules in `pending_dns`, due for its first DNS check,
/// and records `domain.add`. The caller has cleaned and validated it and checked
/// [`www_conflict`].
pub(crate) async fn insert(
    conn: &mut SqliteConnection,
    project_id: Uuid,
    record: &DomainRecord,
    created_by: Option<Uuid>,
    actor: &Actor,
    now: i64,
) -> Result<(), ApiError> {
    sqlx::query(
        "INSERT INTO domains (id, project_id, name, include_www, default_target, default_status, \
         default_keep_path, default_keep_query, state, state_changed_at, created_by, created_at, \
         updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'pending_dns', ?, ?, ?, ?)",
    )
    .bind(record.id)
    .bind(project_id)
    .bind(&record.name)
    .bind(record.include_www)
    .bind(&record.default_target)
    .bind(record.default_status)
    .bind(record.default_keep_path)
    .bind(record.default_keep_query)
    .bind(now)
    .bind(created_by)
    .bind(now)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO domain_checks (domain_id, dns_next_check_at, dns_backoff_from) VALUES (?, ?, ?)",
    )
    .bind(record.id)
    .bind(now)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    let entry = Entry::project(
        project_id,
        "domain.add",
        "domain",
        Some(record.id),
        &record.name,
    )
    .domain(record.id);
    audit::record(conn, now, actor, entry).await?;
    Ok(())
}

/// Starts a claim on a domain another project holds. Returns the transfer's id.
async fn start_transfer(
    state: &AppState,
    tx: &mut SqliteConnection,
    principal: &Principal,
    project_id: Uuid,
    domain_id: Uuid,
    holder: Uuid,
    name: &str,
) -> Result<Uuid, ApiError> {
    let claimed: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM domain_transfers WHERE domain_id = ? AND to_project_id = ?)",
    )
    .bind(domain_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await?;
    if holder == project_id || claimed {
        return Err(ApiError::new(
            ErrorCode::DomainExists,
            "this project already holds or claims the domain",
        ));
    }
    let id = Uuid::now_v7();
    let now = state.now();
    sqlx::query(
        "INSERT INTO domain_transfers (id, domain_id, to_project_id, token, created_by, \
         created_at, next_check_at, backoff_from) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(domain_id)
    .bind(project_id)
    .bind(Uuid::new_v4().simple().to_string())
    .bind(user_id(principal))
    .bind(now)
    .bind(now)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    let entry =
        Entry::project(project_id, "transfer.start", "transfer", Some(id), name).domain(domain_id);
    audit::record(tx, now, &principal.actor(), entry).await?;
    Ok(id)
}

/// Whether another record answers for `www.<name>`, or `name` is the `www` of a record that
/// includes it.
pub(crate) async fn www_conflict(
    conn: &mut SqliteConnection,
    name: &str,
    include_www: bool,
    except: Option<Uuid>,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM domains WHERE id IS NOT ?3 AND \
         ((?2 AND name = 'www.' || ?1) OR (include_www AND 'www.' || name = ?1)))",
    )
    .bind(name)
    .bind(include_www)
    .bind(except)
    .fetch_one(conn)
    .await
}

pub(crate) const ADMIN_HOST_REFUSED: &str = "the admin host cannot redirect";

/// Whether `name` is the host of `public_url` or the name whose `www` it is.
pub(crate) fn is_admin_host(public_url: &str, name: &str) -> bool {
    name::origin_host(public_url)
        .is_some_and(|host| host == name || host.strip_prefix("www.") == Some(name))
}

pub(crate) fn conflict_error() -> ApiError {
    ApiError::new(
        ErrorCode::DomainConflict,
        "the name overlaps another domain through www",
    )
}

/// The user for `created_by` columns. None for an API token.
fn user_id(principal: &Principal) -> Option<Uuid> {
    principal.user().ok().map(|user| user.id)
}

/// Cleans and validates a domain record before a write. Answers with the first problem.
fn checked(record: &mut DomainRecord) -> Result<(), ApiError> {
    clean_domain(record);
    validate_domain(record).map_err(|errors| ApiError::from(errors[0].clone()))
}

async fn get_one(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
) -> Result<Json<apexssl_protocol::Domain>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Viewer).await?;
    Ok(Json(view::existing(&state, domain_id).await?))
}

async fn update(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    body: RequestBody,
) -> Result<Json<apexssl_protocol::Domain>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    // Changing `include_www` needs owner, any other change editor. The role check answers
    // before a body problem, so the body is parsed first and its error kept for after.
    let patch = body.json::<DomainUpdate>();
    let need = match &patch {
        Ok(patch) if patch.include_www.is_some() => AccessRole::Owner,
        _ => AccessRole::Editor,
    };
    let project_id = authz::require_domain(&state, &principal, domain_id, need).await?;
    let patch = patch?;

    let mut tx = store::begin_write(&state.db).await?;
    let stored = store::load(&mut tx, domain_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let before = stored.record;
    let mut record = before.clone();
    if let Some(target) = patch.default_target {
        record.default_target = target;
    }
    if let Some(include_www) = patch.include_www {
        record.include_www = include_www;
    }
    if let Some(status) = patch.default_status {
        record.default_status = status;
    }
    if let Some(keep_path) = patch.default_keep_path {
        record.default_keep_path = keep_path;
    }
    if let Some(keep_query) = patch.default_keep_query {
        record.default_keep_query = keep_query;
    }
    checked(&mut record)?;
    if record == before {
        drop(tx);
        return Ok(Json(view::existing(&state, domain_id).await?));
    }
    let www_added = record.include_www && !before.include_www;
    if www_added && www_conflict(&mut tx, &record.name, true, Some(domain_id)).await? {
        return Err(conflict_error());
    }

    let now = state.now();
    sqlx::query(
        "UPDATE domains SET include_www = ?, default_target = ?, default_status = ?, \
         default_keep_path = ?, default_keep_query = ?, updated_at = ? WHERE id = ?",
    )
    .bind(record.include_www)
    .bind(&record.default_target)
    .bind(record.default_status)
    .bind(record.default_keep_path)
    .bind(record.default_keep_query)
    .bind(now)
    .bind(domain_id)
    .execute(&mut *tx)
    .await?;
    let www_changed = record.include_www != before.include_www;
    if www_changed {
        // Other names are expected now: check DNS again, and the certificates once allowed.
        sqlx::query(
            "UPDATE domain_checks SET dns_next_check_at = ?1, dns_backoff_from = ?1, \
             cert_next_check_at = CASE WHEN ?2 THEN ?1 ELSE cert_next_check_at END \
             WHERE domain_id = ?3",
        )
        .bind(now)
        .bind(stored.state.allows_tls())
        .bind(domain_id)
        .execute(&mut *tx)
        .await?;
    }
    let entry = Entry::project(
        project_id,
        "domain.update",
        "domain",
        Some(domain_id),
        &record.name,
    )
    .domain(domain_id)
    .before(settings_json(&before))
    .after(settings_json(&record));
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    if www_changed {
        state.lifecycle.wake();
    }
    Ok(Json(view::existing(&state, domain_id).await?))
}

fn settings_json(record: &DomainRecord) -> serde_json::Value {
    json!({
        "include_www": record.include_www,
        "default_target": record.default_target,
        "default_status": record.default_status,
        "default_keep_path": record.default_keep_path,
        "default_keep_query": record.default_keep_query,
    })
}

async fn remove(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Owner).await?;
    let mut tx = store::begin_write(&state.db).await?;
    let name: Option<String> =
        sqlx::query_scalar("DELETE FROM domains WHERE id = ? RETURNING name")
            .bind(domain_id)
            .fetch_optional(&mut *tx)
            .await?;
    let name = name.ok_or_else(ApiError::not_found)?;
    let entry = Entry::project(
        project_id,
        "domain.remove",
        "domain",
        Some(domain_id),
        &name,
    )
    .domain(domain_id);
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn check(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
) -> Result<Json<apexssl_protocol::Domain>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Owner).await?;
    state.lifecycle.throttle(domain_id, state.now())?;
    let domain_state = lifecycle::check_dns(&state, domain_id).await?;
    if domain_state.is_some_and(DomainState::allows_tls) {
        lifecycle::check_cert(&state, domain_id).await?;
    }
    Ok(Json(view::existing(&state, domain_id).await?))
}

async fn move_to(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    body: RequestBody,
) -> Result<Json<apexssl_protocol::Domain>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Admin).await?;
    let input: DomainMove = body.json()?;
    let mut tx = store::begin_write(&state.db).await?;
    let row: Option<(Uuid, String)> =
        sqlx::query_as("SELECT project_id, name FROM domains WHERE id = ?")
            .bind(domain_id)
            .fetch_optional(&mut *tx)
            .await?;
    let (from, name) = row.ok_or_else(ApiError::not_found)?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE id = ?)")
        .bind(input.project_id)
        .fetch_one(&mut *tx)
        .await?;
    if !exists {
        return Err(ApiError::validation("project_id", "no such project"));
    }
    if from != input.project_id {
        sqlx::query("UPDATE domains SET project_id = ?, updated_at = ? WHERE id = ?")
            .bind(input.project_id)
            .bind(state.now())
            .bind(domain_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM domain_transfers WHERE domain_id = ?")
            .bind(domain_id)
            .execute(&mut *tx)
            .await?;
        let now = state.now();
        lifecycle::record_move(
            &mut tx,
            now,
            &principal.actor(),
            domain_id,
            &name,
            from,
            input.project_id,
        )
        .await?;
        tx.commit().await?;
        state.live.refresh(&state.db, domain_id).await?;
    }
    Ok(Json(view::existing(&state, domain_id).await?))
}

async fn test(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    body: RequestBody,
) -> Result<Json<TestResult>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Viewer).await?;
    let input: TestRequest = body.json()?;
    let (name, include_www): (String, bool) =
        sqlx::query_as("SELECT name, include_www FROM domains WHERE id = ?")
            .bind(domain_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    let (host, path, query) = split_test_url(&input.url, &name, include_www)?;

    let view = state.live.view();
    let Outcome::Redirect(redirect) = view.resolve(&Request {
        host: &host,
        path,
        query,
    }) else {
        return Err(ApiError::not_found());
    };
    let (matched, rule_id) = match redirect.matched {
        Matched::Rule { id, kind } => {
            let kind = match kind {
                RuleKind::Exact => TestMatch::Exact,
                RuleKind::Prefix => TestMatch::Prefix,
                RuleKind::Regex => TestMatch::Regex,
            };
            (kind, Some(id))
        }
        Matched::Default => (TestMatch::Default, None),
    };
    Ok(Json(TestResult {
        normalized_path: redirect.normalized_path.into_owned(),
        matched,
        rule_id,
        status: redirect.status,
        location: redirect.location,
    }))
}

/// Splits a tester URL into host, path and query. The URL is a path starting with `/`, or an
/// absolute http or https URL on the domain or its `www`.
fn split_test_url<'a>(
    url: &'a str,
    name: &str,
    include_www: bool,
) -> Result<(String, &'a str, Option<&'a str>), ApiError> {
    let invalid = || ApiError::validation("url", "a path, or a URL on this domain");
    let (host, rest) = if url.starts_with('/') {
        (name.to_owned(), url)
    } else {
        let (scheme, rest) = url.split_once("://").ok_or_else(invalid)?;
        if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
            return Err(invalid());
        }
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, rest) = rest.split_at(end);
        let host = authority
            .split(':')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let own = host == name || (include_www && host.strip_prefix("www.") == Some(name));
        if !own {
            return Err(invalid());
        }
        (host, rest)
    };
    let rest = rest.split('#').next().unwrap_or_default();
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (rest, None),
    };
    Ok((host, if path.is_empty() { "/" } else { path }, query))
}

async fn transfers(
    State(state): State<AppState>,
    principal: Principal,
    Path(project_id): Path<String>,
) -> Result<Json<Page<Transfer>>, ApiError> {
    let project_id = parse_id(&project_id)?;
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let items = view::transfers(&state, project_id).await?;
    Ok(Json(Page {
        items,
        next_cursor: None,
    }))
}

async fn check_transfer(
    State(state): State<AppState>,
    principal: Principal,
    Path((project_id, transfer_id)): Path<(String, String)>,
) -> Result<Json<DomainOrTransfer>, ApiError> {
    let project_id = parse_id(&project_id)?;
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let transfer_id = parse_id(&transfer_id)?;
    let domain_id: Uuid = sqlx::query_scalar(
        "SELECT domain_id FROM domain_transfers WHERE id = ? AND to_project_id = ?",
    )
    .bind(transfer_id)
    .bind(project_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    state.lifecycle.throttle(transfer_id, state.now())?;
    if lifecycle::check_transfer(&state, transfer_id, &principal.actor()).await? {
        let domain = view::existing(&state, domain_id).await?;
        return Ok(Json(DomainOrTransfer {
            domain: Some(domain),
            transfer: None,
        }));
    }
    let transfer = view::incoming_transfer(&state, project_id, transfer_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(Json(DomainOrTransfer {
        domain: None,
        transfer: Some(transfer),
    }))
}

async fn cancel_transfer(
    State(state): State<AppState>,
    principal: Principal,
    Path((project_id, transfer_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let project_id = parse_id(&project_id)?;
    principal
        .require(&state.db, project_id, AccessRole::Owner)
        .await?;
    let transfer_id = parse_id(&transfer_id)?;
    let mut tx = store::begin_write(&state.db).await?;
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "DELETE FROM domain_transfers WHERE id = ? AND to_project_id = ? \
         RETURNING domain_id, (SELECT name FROM domains WHERE id = domain_id)",
    )
    .bind(transfer_id)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (domain_id, name) = row.ok_or_else(ApiError::not_found)?;
    let entry = Entry::project(
        project_id,
        "transfer.cancel",
        "transfer",
        Some(transfer_id),
        &name,
    )
    .domain(domain_id);
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

//! Routes for the rules of a domain (`docs/contracts/api.md#rules`). Every write validates the
//! whole domain record with the engine and rebuilds the domain's snapshot before it answers.

use std::collections::{HashMap, HashSet};

use apexssl_engine::{DomainRecord, RuleRecord, ValidationError, clean_domain, validate_domain};
use apexssl_protocol::{
    AccessRole, ChangeKind, ErrorCode, Page, ReplaceResult, Rule, RuleChange, RuleInput,
    RuleKind as WireKind, RuleOrder, RulePatch, RuleSet, RuleSetDefault, RuleValues, routes,
};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::handler::Handler;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::json;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection};
use uuid::Uuid;

use crate::access::{ApiError, Body, Paging, Principal};
use crate::audit::{self, Actor, Entry};
use crate::redirects::authz;
use crate::redirects::query::{day_range, flag};
use crate::redirects::{csv, parse_id, store};
use crate::state::AppState;

use apexssl_engine::RuleKind;

/// Rules per domain.
pub(crate) const MAX_RULES: usize = 100_000;
/// Body limit of `PUT .../rules`.
const REPLACE_BODY_LIMIT: usize = 32 << 20;
const MAX_CHANGES: usize = 1000;
const MAX_PROBLEMS: usize = 100;
/// Changes kept in the audit entry of a replace.
const AUDIT_CHANGES: usize = 100;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            routes::RULES_LIST.path,
            get(list)
                .post(create)
                .put(replace.layer(DefaultBodyLimit::max(REPLACE_BODY_LIMIT))),
        )
        .route(routes::RULES_EXPORT.path, get(export))
        .route(routes::RULES_ORDER.path, put(order))
        .route(
            routes::RULES_GET.path,
            get(get_one).patch(update).delete(remove),
        )
}

pub fn wire_kind(kind: RuleKind) -> WireKind {
    match kind {
        RuleKind::Exact => WireKind::Exact,
        RuleKind::Prefix => WireKind::Prefix,
        RuleKind::Regex => WireKind::Regex,
    }
}

fn engine_kind(kind: WireKind) -> RuleKind {
    match kind {
        WireKind::Exact => RuleKind::Exact,
        WireKind::Prefix => RuleKind::Prefix,
        WireKind::Regex => RuleKind::Regex,
    }
}

#[derive(FromRow)]
struct RuleRow {
    id: Uuid,
    domain_id: Uuid,
    kind: String,
    source: String,
    target: String,
    status: i64,
    keep_query: bool,
    position: i64,
    enabled: bool,
    created_at: i64,
    updated_at: i64,
    hits: i64,
    /// 0 for exact, 1 for prefix, 2 for regex: the order in which the engine matches kinds.
    kind_rank: i64,
}

impl RuleRow {
    fn into_rule(self) -> Rule {
        Rule {
            id: self.id,
            domain_id: self.domain_id,
            kind: wire_kind(RuleKind::from_name(&self.kind).expect("the kind column is checked")),
            source: self.source,
            target: self.target,
            status: u16::try_from(self.status).expect("the status column is checked"),
            keep_query: self.keep_query,
            position: self.position,
            enabled: self.enabled,
            hits: u64::try_from(self.hits).unwrap_or(0),
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

/// Rules with their hits from `from` to `to`, after `prefix`; the caller adds `WHERE` conditions.
fn select(prefix: &str, from: i64, to: i64) -> QueryBuilder<Sqlite> {
    let mut query = QueryBuilder::new(prefix);
    query
        .push(
            "SELECT r.id, r.domain_id, r.kind, r.source, r.target, r.status, r.keep_query, \
             r.position, r.enabled, r.created_at, r.updated_at, \
             CASE r.kind WHEN 'exact' THEN 0 WHEN 'prefix' THEN 1 ELSE 2 END AS kind_rank, \
             coalesce((SELECT sum(h.hits) FROM rule_hits h WHERE h.rule_id = r.id \
             AND h.day BETWEEN ",
        )
        .push_bind(from)
        .push(" AND ")
        .push_bind(to)
        .push("), 0) AS hits FROM rules r WHERE 1 = 1");
    query
}

/// The sort key of a rule in a list: four values that end in the id.
type RuleKey = (i64, i64, String, Uuid);

/// A rule list sort: its cursor name, its key in SQL and the key of a row.
type RuleSort = (&'static str, &'static str, fn(&RuleRow) -> RuleKey);

/// The engine's order: kind, then a regex rule's position, then source.
const BY_ORDER: RuleSort = ("rules.order", "kind_rank, position, source, id", |row| {
    (row.kind_rank, row.position, row.source.clone(), row.id)
});

/// Most hits first, then kind and source.
const BY_HITS: RuleSort = ("rules.hits", "-hits, kind_rank, source, id", |row| {
    (-row.hits, row.kind_rank, row.source.clone(), row.id)
});

type Params = Query<HashMap<String, String>>;

async fn list(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    Query(query): Params,
) -> Result<Json<Page<Rule>>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Viewer).await?;
    let (from, to) = day_range(&query, state.now())?;
    let (sort, key, key_of) = match query.get("sort").map(String::as_str) {
        None | Some("order") => BY_ORDER,
        Some("hits") => BY_HITS,
        Some(_) => return Err(ApiError::bad_request("sort is order or hits")),
    };
    let paging: Paging<RuleKey> = Paging::from_query(sort, &query)?;

    // The outer query names the columns of the inner one, hits and kind_rank among them.
    let mut select = select("SELECT * FROM (", from, to);
    select.push(" AND r.domain_id = ").push_bind(domain_id);
    if let Some(kind) = query.get("kind") {
        let kind =
            RuleKind::from_name(kind).ok_or_else(|| ApiError::bad_request("unknown kind"))?;
        select.push(" AND r.kind = ").push_bind(kind.as_str());
    }
    if let Some(q) = query.get("q").filter(|q| !q.is_empty()) {
        select
            .push(" AND (instr(r.source, ")
            .push_bind(q.clone())
            .push(") > 0 OR instr(r.target, ")
            .push_bind(q.clone())
            .push(") > 0)");
    }
    if let Some(enabled) = flag(&query, "enabled")? {
        select.push(" AND r.enabled = ").push_bind(enabled);
    }
    select.push(") WHERE 1 = 1");
    if let Some((first, second, source, id)) = &paging.after {
        select
            .push(format!(" AND ({key}) > ("))
            .push_bind(*first)
            .push(", ")
            .push_bind(*second)
            .push(", ")
            .push_bind(source.clone())
            .push(", ")
            .push_bind(*id)
            .push(")");
    }
    select
        .push(format!(" ORDER BY {key} LIMIT "))
        .push_bind(paging.fetch());
    let rows: Vec<RuleRow> = select.build_query_as().fetch_all(&state.db).await?;
    let Page { items, next_cursor } = paging.page(rows, key_of);
    Ok(Json(Page {
        items: items.into_iter().map(RuleRow::into_rule).collect(),
        next_cursor,
    }))
}

async fn rule_view(
    state: &AppState,
    domain_id: Uuid,
    rule_id: Uuid,
    (from, to): (i64, i64),
) -> Result<Option<Rule>, ApiError> {
    let mut select = select("", from, to);
    select
        .push(" AND r.domain_id = ")
        .push_bind(domain_id)
        .push(" AND r.id = ")
        .push_bind(rule_id);
    let row: Option<RuleRow> = select.build_query_as().fetch_optional(&state.db).await?;
    Ok(row.map(RuleRow::into_rule))
}

/// A rule after a write, with its hits of the last 30 days.
async fn written(state: &AppState, domain_id: Uuid, rule_id: Uuid) -> Result<Rule, ApiError> {
    let range = day_range(&HashMap::new(), state.now())?;
    rule_view(state, domain_id, rule_id, range)
        .await?
        .ok_or_else(ApiError::not_found)
}

async fn get_one(
    State(state): State<AppState>,
    principal: Principal,
    Path((domain_id, rule_id)): Path<(String, String)>,
    Query(query): Params,
) -> Result<Json<Rule>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Viewer).await?;
    let range = day_range(&query, state.now())?;
    let rule = rule_view(&state, domain_id, parse_id(&rule_id)?, range)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(Json(rule))
}

/// Cleans and validates a record whose rule set changed in one rule. Problems name the rule's
/// field as the single-rule routes take it: `source`, not `rules[3].source`.
fn checked_rule(record: &mut DomainRecord) -> Result<(), ApiError> {
    clean_domain(record);
    validate_domain(record).map_err(|errors| {
        ApiError::from(errors[0].clone()).map_field(|field| {
            field
                .split_once("].")
                .map_or(field, |(_, rest)| rest)
                .to_owned()
        })
    })
}

/// Gives the regex rules positions 1, 2, 3 in their current order and the others 0.
fn renumber(rules: &mut [RuleRecord]) {
    let mut regex: Vec<&mut RuleRecord> = Vec::new();
    for rule in rules.iter_mut() {
        if rule.kind == RuleKind::Regex {
            regex.push(rule);
        } else {
            rule.position = 0;
        }
    }
    regex.sort_by_key(|rule| (rule.position, rule.id));
    for (i, rule) in regex.into_iter().enumerate() {
        rule.position = i64::try_from(i).expect("bounded") + 1;
    }
}

/// Writes the positions that changed between `before` and `after`, for rules in both.
async fn write_positions(
    conn: &mut SqliteConnection,
    before: &[RuleRecord],
    after: &[RuleRecord],
) -> sqlx::Result<()> {
    let old: HashMap<Uuid, i64> = before.iter().map(|r| (r.id, r.position)).collect();
    for rule in after {
        if old
            .get(&rule.id)
            .is_some_and(|&position| position != rule.position)
        {
            sqlx::query("UPDATE rules SET position = ? WHERE id = ?")
                .bind(rule.position)
                .bind(rule.id)
                .execute(&mut *conn)
                .await?;
        }
    }
    Ok(())
}

async fn insert_rule(
    conn: &mut SqliteConnection,
    domain_id: Uuid,
    rule: &RuleRecord,
    now: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO rules (id, domain_id, kind, source, target, status, keep_query, position, \
         enabled, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(rule.id)
    .bind(domain_id)
    .bind(rule.kind.as_str())
    .bind(&rule.source)
    .bind(&rule.target)
    .bind(rule.status)
    .bind(rule.keep_query)
    .bind(rule.position)
    .bind(rule.enabled)
    .bind(now)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

async fn update_rule(conn: &mut SqliteConnection, rule: &RuleRecord, now: i64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE rules SET kind = ?, source = ?, target = ?, status = ?, keep_query = ?, \
         position = ?, enabled = ?, updated_at = ? WHERE id = ?",
    )
    .bind(rule.kind.as_str())
    .bind(&rule.source)
    .bind(&rule.target)
    .bind(rule.status)
    .bind(rule.keep_query)
    .bind(rule.position)
    .bind(rule.enabled)
    .bind(now)
    .bind(rule.id)
    .execute(conn)
    .await?;
    Ok(())
}

fn rule_json(rule: &RuleRecord) -> serde_json::Value {
    json!({
        "kind": rule.kind.as_str(),
        "source": rule.source,
        "target": rule.target,
        "status": rule.status,
        "keep_query": rule.keep_query,
        "enabled": rule.enabled,
    })
}

fn rule_entry(project_id: Uuid, domain_id: Uuid, action: &'static str, rule: &RuleRecord) -> Entry {
    Entry::project(project_id, action, "rule", Some(rule.id), &rule.source).domain(domain_id)
}

/// Loads a domain for a write in `tx`.
async fn load(conn: &mut SqliteConnection, domain_id: Uuid) -> Result<DomainRecord, ApiError> {
    Ok(store::load(conn, domain_id)
        .await?
        .ok_or_else(ApiError::not_found)?
        .record)
}

async fn create(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    body: Body,
) -> Result<(StatusCode, Json<Rule>), ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Editor).await?;
    let input: RuleInput = body.json()?;

    let mut tx = store::begin_write(&state.db).await?;
    let mut record = load(&mut tx, domain_id).await?;
    if record.rules.len() >= MAX_RULES {
        return Err(ApiError::new(
            ErrorCode::TooLarge,
            "a domain holds at most 100,000 rules",
        ));
    }
    let before = record.rules.clone();
    let id = Uuid::now_v7();
    record.rules.push(RuleRecord {
        id,
        kind: engine_kind(input.kind),
        source: input.source,
        target: input.target,
        status: input.status.unwrap_or(301),
        keep_query: input.keep_query.unwrap_or(false),
        // A new regex rule goes last.
        position: i64::MAX,
        enabled: input.enabled.unwrap_or(true),
    });
    renumber(&mut record.rules);
    checked_rule(&mut record)?;

    let now = state.now();
    let rule = record
        .rules
        .iter()
        .find(|r| r.id == id)
        .expect("just added");
    insert_rule(&mut tx, domain_id, rule, now).await?;
    write_positions(&mut tx, &before, &record.rules).await?;
    let entry = rule_entry(project_id, domain_id, "rule.create", rule);
    audit::record(&mut tx, now, &principal.actor(), entry).await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    Ok((
        StatusCode::CREATED,
        Json(written(&state, domain_id, id).await?),
    ))
}

async fn update(
    State(state): State<AppState>,
    principal: Principal,
    Path((domain_id, rule_id)): Path<(String, String)>,
    body: Body,
) -> Result<Json<Rule>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Editor).await?;
    let patch: RulePatch = body.json()?;
    let rule_id = parse_id(&rule_id)?;

    let mut tx = store::begin_write(&state.db).await?;
    let mut record = load(&mut tx, domain_id).await?;
    let before = record.rules.clone();
    let rule = record
        .rules
        .iter_mut()
        .find(|rule| rule.id == rule_id)
        .ok_or_else(ApiError::not_found)?;
    let old = rule.clone();
    if let Some(kind) = patch.kind {
        let kind = engine_kind(kind);
        if kind != rule.kind && kind == RuleKind::Regex {
            rule.position = i64::MAX;
        }
        rule.kind = kind;
    }
    if let Some(source) = patch.source {
        rule.source = source;
    }
    if let Some(target) = patch.target {
        rule.target = target;
    }
    if let Some(status) = patch.status {
        rule.status = status;
    }
    if let Some(keep_query) = patch.keep_query {
        rule.keep_query = keep_query;
    }
    if let Some(enabled) = patch.enabled {
        rule.enabled = enabled;
    }
    renumber(&mut record.rules);
    checked_rule(&mut record)?;

    let rule = record
        .rules
        .iter()
        .find(|r| r.id == rule_id)
        .expect("present");
    if *rule != old {
        let now = state.now();
        update_rule(&mut tx, rule, now).await?;
        write_positions(&mut tx, &before, &record.rules).await?;
        let entry = rule_entry(project_id, domain_id, "rule.update", rule)
            .before(rule_json(&old))
            .after(rule_json(rule));
        audit::record(&mut tx, now, &principal.actor(), entry).await?;
        tx.commit().await?;
        state.live.refresh(&state.db, domain_id).await?;
    }
    Ok(Json(written(&state, domain_id, rule_id).await?))
}

async fn remove(
    State(state): State<AppState>,
    principal: Principal,
    Path((domain_id, rule_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Editor).await?;
    let rule_id = parse_id(&rule_id)?;

    let mut tx = store::begin_write(&state.db).await?;
    let mut record = load(&mut tx, domain_id).await?;
    let before = record.rules.clone();
    let index = record
        .rules
        .iter()
        .position(|rule| rule.id == rule_id)
        .ok_or_else(ApiError::not_found)?;
    let rule = record.rules.remove(index);
    renumber(&mut record.rules);
    sqlx::query("DELETE FROM rules WHERE id = ?")
        .bind(rule_id)
        .execute(&mut *tx)
        .await?;
    write_positions(&mut tx, &before, &record.rules).await?;
    let entry = rule_entry(project_id, domain_id, "rule.delete", &rule);
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn order(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    body: Body,
) -> Result<StatusCode, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Editor).await?;
    let input: RuleOrder = body.json()?;

    let mut tx = store::begin_write(&state.db).await?;
    let mut record = load(&mut tx, domain_id).await?;
    let before = record.rules.clone();
    let regex: HashSet<Uuid> = record
        .rules
        .iter()
        .filter(|rule| rule.kind == RuleKind::Regex)
        .map(|rule| rule.id)
        .collect();
    let given: HashSet<Uuid> = input.rule_ids.iter().copied().collect();
    if given != regex || given.len() != input.rule_ids.len() {
        return Err(ApiError::validation(
            "rule_ids",
            "list every regex rule of the domain once",
        ));
    }
    let positions: HashMap<Uuid, i64> = input
        .rule_ids
        .iter()
        .zip(1..)
        .map(|(id, position)| (*id, position))
        .collect();
    for rule in &mut record.rules {
        if let Some(&position) = positions.get(&rule.id) {
            rule.position = position;
        }
    }
    write_positions(&mut tx, &before, &record.rules).await?;
    let entry = Entry::project(
        project_id,
        "rule.reorder",
        "domain",
        Some(domain_id),
        &record.name,
    )
    .domain(domain_id)
    .after(json!({ "rule_ids": input.rule_ids }));
    audit::record(&mut tx, state.now(), &principal.actor(), entry).await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn export(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    authz::require_domain(&state, &principal, domain_id, AccessRole::Viewer).await?;
    let mut conn = state.db.acquire().await?;
    let record = load(&mut conn, domain_id).await?;
    Ok((
        [(CONTENT_TYPE, "text/csv; charset=utf-8")],
        csv::export(&record),
    ))
}

/// A replace body from JSON or CSV, with how to name its fields in problems.
struct Replacement {
    default: Option<RuleSetDefault>,
    rules: Vec<RuleInput>,
    problems: Vec<ApiError>,
    /// The CSV data row of each rule and of the default row. None for JSON.
    rows: Option<(Vec<usize>, Option<usize>)>,
}

impl Replacement {
    fn read(body: &Body) -> Result<Self, ApiError> {
        match body.media_type.as_deref() {
            Some("text/csv") => {
                let parsed = csv::parse(&body.bytes)?;
                let (rows, rules) = parsed.rules.into_iter().unzip();
                let default_row = parsed.default.as_ref().map(|(row, _)| *row);
                Ok(Self {
                    default: parsed.default.map(|(_, default)| default),
                    rules,
                    problems: parsed.problems,
                    rows: Some((rows, default_row)),
                })
            }
            _ => {
                let set: RuleSet = body.json()?;
                Ok(Self {
                    default: set.default,
                    rules: set.rules,
                    problems: Vec::new(),
                    rows: None,
                })
            }
        }
    }

    /// Names an engine field the way the body named it.
    fn field(&self, field: &str) -> String {
        let default_column = |field: &str| {
            field
                .strip_prefix("default_")
                .map(|column| column.to_owned())
        };
        match &self.rows {
            None => match default_column(field) {
                Some(column) if self.default.is_some() => format!("default.{column}"),
                _ => field.to_owned(),
            },
            Some((rows, default_row)) => {
                if let Some(rest) = field.strip_prefix("rules[")
                    && let Some((index, column)) = rest.split_once("].")
                    && let Some(row) = index.parse::<usize>().ok().and_then(|i| rows.get(i))
                {
                    return format!("rules[{row}].{column}");
                }
                match (default_column(field), default_row) {
                    (Some(column), Some(row)) => format!("rules[{row}].{column}"),
                    _ => field.to_owned(),
                }
            }
        }
    }
}

fn values(rule: &RuleRecord) -> RuleValues {
    RuleValues {
        target: rule.target.clone(),
        status: rule.status,
        keep_query: rule.keep_query,
        enabled: rule.enabled,
    }
}

async fn replace(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    Query(query): Params,
    body: Body,
) -> Result<Json<ReplaceResult>, ApiError> {
    let domain_id = parse_id(&domain_id)?;
    let project_id =
        authz::require_domain(&state, &principal, domain_id, AccessRole::Editor).await?;
    let dry_run = flag(&query, "dry_run")?.unwrap_or(false);
    let mut input = Replacement::read(&body)?;
    if input.rules.len() > MAX_RULES {
        return Err(ApiError::new(
            ErrorCode::TooLarge,
            "a domain holds at most 100,000 rules",
        ));
    }

    let mut tx = store::begin_write(&state.db).await?;
    let before = load(&mut tx, domain_id).await?;
    let mut plan = plan_replace(&before, input.default.as_ref(), &input.rules, dry_run);
    let mut problems = std::mem::take(&mut input.problems);
    problems.extend(
        plan.errors
            .iter()
            .map(|error| ApiError::from(error.clone()).map_field(|field| input.field(field))),
    );

    if dry_run {
        plan.result.errors = problems
            .iter()
            .take(MAX_PROBLEMS)
            .map(|problem| apexssl_protocol::FieldProblem {
                field: problem.field().unwrap_or_default().to_owned(),
                message: problem.message().to_owned(),
            })
            .collect();
        return Ok(Json(plan.result));
    }
    if let Some(problem) = problems.into_iter().next() {
        return Err(problem);
    }
    if plan.changes_nothing(&before) {
        return Ok(Json(plan.result));
    }
    apply_replace(
        &mut tx,
        project_id,
        &before,
        &plan,
        &principal.actor(),
        state.now(),
    )
    .await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    Ok(Json(plan.result))
}

/// A replace of a domain's default and rule set, worked out against the stored record. The
/// dry run answers its `result`; [`apply_replace`] writes it.
pub(crate) struct Plan {
    pub after: DomainRecord,
    pub result: ReplaceResult,
    /// The engine's problems, with fields as it names them: `rules[3].source`.
    pub errors: Vec<ValidationError>,
}

impl Plan {
    /// Whether writing the plan would change no stored value.
    pub fn changes_nothing(&self, before: &DomainRecord) -> bool {
        let r = &self.result;
        let positions = |record: &DomainRecord| {
            let mut positions: Vec<(Uuid, i64)> =
                record.rules.iter().map(|r| (r.id, r.position)).collect();
            positions.sort_unstable();
            positions
        };
        r.added == 0
            && r.changed == 0
            && r.removed == 0
            && !r.default_changed
            && positions(before) == positions(&self.after)
    }
}

/// Matches `rules` to the rules of `before` by kind and source, cleans and validates the
/// result. A matched rule keeps its id. Regex rules take their positions from their order.
pub(crate) fn plan_replace(
    before: &DomainRecord,
    default: Option<&RuleSetDefault>,
    rules: &[RuleInput],
    dry_run: bool,
) -> Plan {
    let existing: HashMap<(RuleKind, &str), &RuleRecord> = before
        .rules
        .iter()
        .map(|rule| ((rule.kind, rule.source.as_str()), rule))
        .collect();
    let mut after = DomainRecord {
        rules: Vec::with_capacity(rules.len()),
        ..before.clone()
    };
    if let Some(default) = default {
        after.default_target = default.target.clone();
        after.default_status = default.status;
        after.default_keep_path = default.keep_path;
        after.default_keep_query = default.keep_query;
    }
    let mut regex_position = 0;
    for rule in rules {
        let kind = engine_kind(rule.kind);
        let position = if kind == RuleKind::Regex {
            regex_position += 1;
            regex_position
        } else {
            0
        };
        let id = existing
            .get(&(kind, rule.source.as_str()))
            .map_or_else(Uuid::now_v7, |rule| rule.id);
        after.rules.push(RuleRecord {
            id,
            kind,
            source: rule.source.clone(),
            target: rule.target.clone(),
            status: rule.status.unwrap_or(301),
            keep_query: rule.keep_query.unwrap_or(false),
            position,
            enabled: rule.enabled.unwrap_or(true),
        });
    }
    clean_domain(&mut after);
    let errors = validate_domain(&after).err().unwrap_or_default();

    let old: HashMap<Uuid, &RuleRecord> = before.rules.iter().map(|r| (r.id, r)).collect();
    let kept: HashSet<Uuid> = after.rules.iter().map(|r| r.id).collect();
    let mut result = ReplaceResult {
        dry_run,
        added: 0,
        changed: 0,
        removed: 0,
        unchanged: 0,
        default_changed: (
            &after.default_target,
            after.default_status,
            after.default_keep_path,
            after.default_keep_query,
        ) != (
            &before.default_target,
            before.default_status,
            before.default_keep_path,
            before.default_keep_query,
        ),
        changes: Vec::new(),
        changes_truncated: false,
        errors: Vec::new(),
    };
    let change = |result: &mut ReplaceResult, change, rule: &RuleRecord, before, after| {
        if result.changes.len() < MAX_CHANGES {
            result.changes.push(RuleChange {
                change,
                kind: wire_kind(rule.kind),
                source: rule.source.clone(),
                before,
                after,
            });
        } else {
            result.changes_truncated = true;
        }
    };
    for rule in &after.rules {
        match old.get(&rule.id) {
            None => {
                result.added += 1;
                change(
                    &mut result,
                    ChangeKind::Added,
                    rule,
                    None,
                    Some(values(rule)),
                );
            }
            Some(old) if values(old) != values(rule) => {
                result.changed += 1;
                let (before, after) = (Some(values(old)), Some(values(rule)));
                change(&mut result, ChangeKind::Changed, rule, before, after);
            }
            Some(_) => result.unchanged += 1,
        }
    }
    for rule in before.rules.iter().filter(|r| !kept.contains(&r.id)) {
        result.removed += 1;
        change(
            &mut result,
            ChangeKind::Removed,
            rule,
            Some(values(rule)),
            None,
        );
    }
    Plan {
        after,
        result,
        errors,
    }
}

/// Writes a plan without errors in `conn` and records one `rule.replace` entry. The caller
/// commits and refreshes the live snapshot.
pub(crate) async fn apply_replace(
    conn: &mut SqliteConnection,
    project_id: Uuid,
    before: &DomainRecord,
    plan: &Plan,
    actor: &Actor,
    now: i64,
) -> Result<(), ApiError> {
    let (after, result) = (&plan.after, &plan.result);
    let old: HashMap<Uuid, &RuleRecord> = before.rules.iter().map(|r| (r.id, r)).collect();
    let kept: HashSet<Uuid> = after.rules.iter().map(|r| r.id).collect();
    for rule in before.rules.iter().filter(|r| !kept.contains(&r.id)) {
        sqlx::query("DELETE FROM rules WHERE id = ?")
            .bind(rule.id)
            .execute(&mut *conn)
            .await?;
    }
    for rule in &after.rules {
        match old.get(&rule.id) {
            None => insert_rule(conn, after.id, rule, now).await?,
            Some(old) if values(old) != values(rule) => update_rule(conn, rule, now).await?,
            Some(_) => {}
        }
    }
    write_positions(conn, &before.rules, &after.rules).await?;
    if result.default_changed {
        sqlx::query(
            "UPDATE domains SET default_target = ?, default_status = ?, default_keep_path = ?, \
             default_keep_query = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&after.default_target)
        .bind(after.default_status)
        .bind(after.default_keep_path)
        .bind(after.default_keep_query)
        .bind(now)
        .bind(after.id)
        .execute(&mut *conn)
        .await?;
    }
    let entry = Entry::project(
        project_id,
        "rule.replace",
        "domain",
        Some(after.id),
        &after.name,
    )
    .domain(after.id)
    .after(json!({
            "added": result.added,
            "changed": result.changed,
            "removed": result.removed,
            "unchanged": result.unchanged,
            "default_changed": result.default_changed,
            "changes": &result.changes[..result.changes.len().min(AUDIT_CHANGES)],
    }));
    audit::record(conn, now, actor, entry).await?;
    Ok(())
}

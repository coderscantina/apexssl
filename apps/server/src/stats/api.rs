//! Stats routes (`docs/contracts/api.md#stats-and-unmatched-paths`).

use std::collections::HashMap;

use apexssl_protocol::{
    AccessRole, DomainDay, DomainStats, Page, RuleDay, RuleStats, UnmatchedPath, routes,
};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use uuid::Uuid;

use super::days::{fill, format_day};
use crate::access::{ApiError, Paging, Principal};
use crate::redirects::query::day_range;
use crate::redirects::{authz, parse_id};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(routes::STATS_DOMAIN.path, get(domain))
        .route(routes::STATS_RULE.path, get(rule))
        .route(routes::STATS_UNMATCHED.path, get(unmatched))
}

type Params = Query<HashMap<String, String>>;

/// Checks the viewer role on the domain and reads the day range.
async fn viewed(
    state: &AppState,
    principal: &Principal,
    domain_id: &str,
    query: &HashMap<String, String>,
) -> Result<(Uuid, i64, i64), ApiError> {
    let domain_id = parse_id(domain_id)?;
    authz::require_domain(state, principal, domain_id, AccessRole::Viewer).await?;
    let (from, to) = day_range(query, state.now())?;
    Ok((domain_id, from, to))
}

async fn domain(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    Query(query): Params,
) -> Result<Json<DomainStats>, ApiError> {
    let (domain_id, from, to) = viewed(&state, &principal, &domain_id, &query).await?;
    let rows: Vec<(i64, i64, i64, i64)> = sqlx::query_as(
        "SELECT day, rule_hits, default_hits, unmatched_hits FROM domain_hits
         WHERE domain_id = ? AND day BETWEEN ? AND ?",
    )
    .bind(domain_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.db)
    .await?;
    let rows = rows
        .into_iter()
        .map(|(day, rule, default, unmatched)| (day, (hits(rule), hits(default), hits(unmatched))));
    let days = (from..)
        .zip(fill(from, to, rows))
        .map(
            |(day, (rule_hits, default_hits, unmatched_hits))| DomainDay {
                day: format_day(day),
                rule_hits,
                default_hits,
                unmatched_hits,
            },
        )
        .collect();
    Ok(Json(DomainStats {
        from: format_day(from),
        to: format_day(to),
        days,
    }))
}

async fn rule(
    State(state): State<AppState>,
    principal: Principal,
    Path((domain_id, rule_id)): Path<(String, String)>,
    Query(query): Params,
) -> Result<Json<RuleStats>, ApiError> {
    let (domain_id, from, to) = viewed(&state, &principal, &domain_id, &query).await?;
    let rule_id = parse_id(&rule_id)?;
    let exists: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM rules WHERE id = ? AND domain_id = ?")
            .bind(rule_id)
            .bind(domain_id)
            .fetch_optional(&state.db)
            .await?;
    exists.ok_or_else(ApiError::not_found)?;
    let rows: Vec<(i64, i64)> =
        sqlx::query_as("SELECT day, hits FROM rule_hits WHERE rule_id = ? AND day BETWEEN ? AND ?")
            .bind(rule_id)
            .bind(from)
            .bind(to)
            .fetch_all(&state.db)
            .await?;
    let rows = rows.into_iter().map(|(day, count)| (day, hits(count)));
    let days = (from..)
        .zip(fill(from, to, rows))
        .map(|(day, hits)| RuleDay {
            day: format_day(day),
            hits,
        })
        .collect();
    Ok(Json(RuleStats {
        from: format_day(from),
        to: format_day(to),
        days,
    }))
}

async fn unmatched(
    State(state): State<AppState>,
    principal: Principal,
    Path(domain_id): Path<String>,
    Query(query): Params,
) -> Result<Json<Page<UnmatchedPath>>, ApiError> {
    let (domain_id, from, to) = viewed(&state, &principal, &domain_id, &query).await?;
    // Most hits first, then by path, which names the row. The key holds the hits negated.
    let paging: Paging<(i64, String)> = Paging::from_query("unmatched", &query)?;
    let (after_hits, after_path) = paging.after.clone().unzip();
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT path, sum(hits) AS total, max(day) FROM unmatched_paths
         WHERE domain_id = ?1 AND day BETWEEN ?2 AND ?3
         GROUP BY path HAVING ?4 IS NULL OR (-sum(hits), path) > (?4, ?5)
         ORDER BY -sum(hits), path LIMIT ?6",
    )
    .bind(domain_id)
    .bind(from)
    .bind(to)
    .bind(after_hits)
    .bind(after_path)
    .bind(paging.fetch())
    .fetch_all(&state.db)
    .await?;
    let Page {
        items: rows,
        next_cursor,
    } = paging.page(rows, |(path, total, _)| (-total, path.clone()));
    let items = rows
        .into_iter()
        .map(|(path, total, last_day)| UnmatchedPath {
            path,
            hits: hits(total),
            last_day: format_day(last_day),
        })
        .collect();
    Ok(Json(Page { items, next_cursor }))
}

fn hits(count: i64) -> u64 {
    u64::try_from(count).unwrap_or(0)
}

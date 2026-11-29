//! The domain and transfer answers of the API, read from SQLite.

use apexssl_protocol::{
    CertError, Domain, DomainCertificate, DomainDns, DomainState, DomainSummary, IssuanceError,
    IssuanceReason, Page, Transfer, TransferDirection,
};
use sqlx::{FromRow, QueryBuilder, Sqlite};
use uuid::Uuid;

use crate::access::{ApiError, Paging};
use crate::dns::{self, Answers, Expected, Lookups};
use crate::domains::settings::{self, Addresses};
use crate::state::AppState;
use crate::stats;

macro_rules! domain_select {
    () => {
        "SELECT d.id, d.project_id, p.name AS project_name, d.name, d.include_www, \
     d.state, d.default_target, d.default_status, d.default_keep_path, d.default_keep_query, \
     d.state_changed_at, d.created_at, d.updated_at, \
     c.dns_ok, c.dns_checked_at, c.dns_next_check_at, c.dns_records, \
     c.cert_checked_at, c.cert_not_after, c.cert_issuer, c.cert_error, \
     c.issuance_reason, c.issuance_message, c.issuance_failed_at, \
     (SELECT count(*) FROM rules r WHERE r.domain_id = d.id) AS rule_count, \
     EXISTS (SELECT 1 FROM domain_transfers t WHERE t.domain_id = d.id) AS transfer_pending \
     FROM domains d JOIN projects p ON p.id = d.project_id \
     JOIN domain_checks c ON c.domain_id = d.id"
    };
}

#[derive(FromRow)]
struct DomainRow {
    id: Uuid,
    project_id: Uuid,
    project_name: String,
    name: String,
    include_www: bool,
    state: String,
    default_target: String,
    default_status: i64,
    default_keep_path: bool,
    default_keep_query: bool,
    state_changed_at: i64,
    created_at: i64,
    updated_at: i64,
    dns_ok: bool,
    dns_checked_at: Option<i64>,
    dns_next_check_at: Option<i64>,
    dns_records: Option<String>,
    cert_checked_at: Option<i64>,
    cert_not_after: Option<i64>,
    cert_issuer: Option<String>,
    cert_error: Option<String>,
    issuance_reason: Option<String>,
    issuance_message: Option<String>,
    issuance_failed_at: Option<i64>,
    rule_count: i64,
    transfer_pending: bool,
}

impl DomainRow {
    fn state(&self) -> DomainState {
        DomainState::from_name(&self.state).expect("the state column is checked")
    }

    fn into_domain(self, addresses: &Addresses) -> Domain {
        let lookups: Lookups = self
            .dns_records
            .as_deref()
            .and_then(|json| serde_json::from_str(json).ok())
            .unwrap_or_default();
        let expected = Expected {
            name: &self.name,
            include_www: self.include_www,
            ipv4: addresses.ipv4.as_deref(),
            ipv6: addresses.ipv6.as_deref(),
        };
        let records = dns::evaluate(&expected, &lookups).records;
        let state = self.state();
        let issuance_error = match (
            self.issuance_reason
                .as_deref()
                .and_then(IssuanceReason::from_name),
            self.issuance_message,
            self.issuance_failed_at,
        ) {
            (Some(reason), Some(message), Some(failed_at)) => Some(IssuanceError {
                reason,
                message,
                failed_at,
            }),
            _ => None,
        };
        Domain {
            state,
            id: self.id,
            project_id: self.project_id,
            project_name: self.project_name,
            name: self.name,
            include_www: self.include_www,
            dns_ok: self.dns_ok,
            default_target: self.default_target,
            default_status: status(self.default_status),
            default_keep_path: self.default_keep_path,
            default_keep_query: self.default_keep_query,
            rule_count: count(self.rule_count),
            created_at: self.created_at,
            state_changed_at: self.state_changed_at,
            dns: DomainDns {
                checked_at: self.dns_checked_at,
                next_check_at: self.dns_next_check_at,
                records,
            },
            certificate: DomainCertificate {
                checked_at: self.cert_checked_at,
                not_after: self.cert_not_after,
                issuer: self.cert_issuer,
                error: self.cert_error.as_deref().and_then(CertError::from_name),
                issuance_error,
            },
            transfer_pending: self.transfer_pending,
            updated_at: self.updated_at,
        }
    }
}

fn status(value: i64) -> u16 {
    u16::try_from(value).expect("status columns are checked")
}

fn count(value: i64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// One domain, or None when it does not exist.
pub async fn domain(state: &AppState, id: Uuid) -> Result<Option<Domain>, ApiError> {
    let row: Option<DomainRow> = sqlx::query_as(concat!(domain_select!(), " WHERE d.id = ?"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let addresses = settings::addresses(&state.db).await?;
    Ok(Some(row.into_domain(&addresses)))
}

/// One domain that must exist, for answers after a write.
pub async fn existing(state: &AppState, id: Uuid) -> Result<Domain, ApiError> {
    domain(state, id).await?.ok_or_else(ApiError::not_found)
}

pub struct Filter<'a> {
    /// Only this project.
    pub project: Option<Uuid>,
    /// Only these projects. None for all.
    pub visible: Option<&'a [Uuid]>,
    pub q: Option<&'a str>,
    pub state: Option<DomainState>,
}

/// The sort key of a domain: whether it is calm (active with DNS in order), its name and id.
pub type DomainKey = (bool, String, Uuid);

const KEY: &str = "(d.state = 'active' AND c.dns_ok = 1), d.name, d.id";

/// A page of domains, those that need attention first, then by name.
pub async fn list(
    state: &AppState,
    filter: Filter<'_>,
    paging: Paging<DomainKey>,
) -> Result<Page<DomainSummary>, ApiError> {
    let mut query = QueryBuilder::<Sqlite>::new(domain_select!());
    query.push(" WHERE 1 = 1");
    if let Some(project) = filter.project {
        query.push(" AND d.project_id = ").push_bind(project);
    }
    if let Some(visible) = filter.visible {
        // NULL keeps the list valid when it is empty and matches nothing.
        query.push(" AND d.project_id IN (NULL");
        for project in visible {
            query.push(", ").push_bind(*project);
        }
        query.push(")");
    }
    if let Some(q) = filter.q.filter(|q| !q.is_empty()) {
        query
            .push(" AND instr(d.name, ")
            .push_bind(q.to_ascii_lowercase())
            .push(") > 0");
    }
    if let Some(domain_state) = filter.state {
        query
            .push(" AND d.state = ")
            .push_bind(domain_state.as_str());
    }
    if let Some((calm, name, id)) = &paging.after {
        query
            .push(format!(" AND ({KEY}) > ("))
            .push_bind(*calm)
            .push(", ")
            .push_bind(name.clone())
            .push(", ")
            .push_bind(*id)
            .push(")");
    }
    query
        .push(format!(" ORDER BY {KEY} LIMIT "))
        .push_bind(paging.fetch());
    let rows: Vec<DomainRow> = query.build_query_as().fetch_all(&state.db).await?;
    let Page {
        items: rows,
        next_cursor,
    } = paging.page(rows, |row| {
        (
            row.state == "active" && row.dns_ok,
            row.name.clone(),
            row.id,
        )
    });

    let today = stats::day_of(state.now());
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let hits_30d = stats::domain_days(&state.db, row.id, today - 29, today).await?;
        items.push(DomainSummary {
            state: row.state(),
            id: row.id,
            project_id: row.project_id,
            project_name: row.project_name,
            name: row.name,
            include_www: row.include_www,
            dns_ok: row.dns_ok,
            default_target: row.default_target,
            default_status: status(row.default_status),
            rule_count: count(row.rule_count),
            hits_today: hits_30d.last().copied().unwrap_or(0),
            hits_30d,
            created_at: row.created_at,
        });
    }
    Ok(Page { items, next_cursor })
}

#[derive(FromRow)]
struct TransferRow {
    id: Uuid,
    domain_name: String,
    to_project_id: Uuid,
    token: String,
    checked_at: Option<i64>,
    next_check_at: i64,
    created_at: i64,
    found: Option<String>,
}

macro_rules! transfer_select {
    () => {
        "SELECT t.id, d.name AS domain_name, t.to_project_id, t.token, \
     t.checked_at, t.next_check_at, t.created_at, t.found \
     FROM domain_transfers t JOIN domains d ON d.id = t.domain_id"
    };
}

impl TransferRow {
    fn into_transfer(self, project_id: Uuid) -> Transfer {
        let incoming = self.to_project_id == project_id;
        let record = incoming.then(|| {
            let answers: Option<Answers> = self
                .found
                .as_deref()
                .and_then(|json| serde_json::from_str(json).ok());
            dns::transfer_record(&self.domain_name, &self.token, answers.as_ref())
        });
        Transfer {
            id: self.id,
            domain_name: self.domain_name,
            direction: if incoming {
                TransferDirection::Incoming
            } else {
                TransferDirection::Outgoing
            },
            record,
            checked_at: self.checked_at,
            next_check_at: Some(self.next_check_at),
            created_at: self.created_at,
        }
    }
}

/// The transfers a project started, then those of its domains, oldest first.
pub async fn transfers(state: &AppState, project_id: Uuid) -> Result<Vec<Transfer>, ApiError> {
    let rows: Vec<TransferRow> = sqlx::query_as(concat!(
        transfer_select!(),
        " WHERE t.to_project_id = ?1 OR d.project_id = ?1 \
         ORDER BY t.to_project_id = ?1 DESC, t.id"
    ))
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| row.into_transfer(project_id))
        .collect())
}

/// A transfer `project_id` started, or None.
pub async fn incoming_transfer(
    state: &AppState,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<Transfer>, ApiError> {
    let row: Option<TransferRow> = sqlx::query_as(concat!(
        transfer_select!(),
        " WHERE t.id = ? AND t.to_project_id = ?"
    ))
    .bind(id)
    .bind(project_id)
    .fetch_optional(&state.db)
    .await?;
    Ok(row.map(|row| row.into_transfer(project_id)))
}

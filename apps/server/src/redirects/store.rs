//! Reads domain records and their rules from SQLite, for the snapshot and for writes.

use apexssl_engine::{DomainRecord, RuleKind, RuleRecord};
use apexssl_protocol::DomainState;
use futures_util::TryStreamExt;
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

#[derive(FromRow)]
struct DomainRow {
    id: Uuid,
    project_id: Uuid,
    name: String,
    include_www: bool,
    default_target: String,
    default_status: i64,
    default_keep_path: bool,
    default_keep_query: bool,
    state: String,
}

#[derive(FromRow)]
pub(crate) struct RuleRow {
    pub id: Uuid,
    pub domain_id: Uuid,
    pub kind: String,
    pub source: String,
    pub target: String,
    pub status: i64,
    pub keep_query: bool,
    pub position: i64,
    pub enabled: bool,
}

impl RuleRow {
    pub fn record(self) -> RuleRecord {
        RuleRecord {
            id: self.id,
            kind: RuleKind::from_name(&self.kind).expect("the kind column is checked"),
            source: self.source,
            target: self.target,
            status: status(self.status),
            keep_query: self.keep_query,
            position: self.position,
            enabled: self.enabled,
        }
    }
}

/// A domain record with the columns around it that the snapshot and writes need.
#[derive(Debug, Clone)]
pub struct StoredDomain {
    pub record: DomainRecord,
    pub project_id: Uuid,
    pub state: DomainState,
}

macro_rules! domain_columns {
    () => {
        "id, project_id, name, include_www, default_target, default_status, \
         default_keep_path, default_keep_query, state"
    };
}
macro_rules! rule_columns {
    () => {
        "id, domain_id, kind, source, target, status, keep_query, position, enabled"
    };
}

impl DomainRow {
    fn into_stored(self, rules: Vec<RuleRecord>) -> StoredDomain {
        StoredDomain {
            project_id: self.project_id,
            state: DomainState::from_name(&self.state).expect("the state column is checked"),
            record: DomainRecord {
                id: self.id,
                name: self.name,
                include_www: self.include_www,
                default_target: self.default_target,
                default_status: status(self.default_status),
                default_keep_path: self.default_keep_path,
                default_keep_query: self.default_keep_query,
                rules,
            },
        }
    }
}

fn status(value: i64) -> u16 {
    u16::try_from(value).expect("status columns are checked")
}

/// Every domain with its rules, in id order, for the snapshot at start. Only one domain's rules
/// are in memory at a time, so startup leaves little freed memory behind between the snapshot's.
pub async fn load_each(db: &SqlitePool, mut each: impl FnMut(StoredDomain)) -> sqlx::Result<()> {
    let domains: Vec<DomainRow> = sqlx::query_as(concat!(
        "SELECT ",
        domain_columns!(),
        " FROM domains ORDER BY id"
    ))
    .fetch_all(db)
    .await?;
    let mut rules = sqlx::query_as::<_, RuleRow>(concat!(
        "SELECT ",
        rule_columns!(),
        " FROM rules ORDER BY domain_id"
    ))
    .fetch(db);

    let mut next = rules.try_next().await?;
    for domain in domains {
        let mut own = Vec::new();
        while let Some(rule) = next.take_if(|rule| rule.domain_id <= domain.id) {
            // Rows of domains without a row in `domains` cannot exist, the foreign key cascades.
            if rule.domain_id == domain.id {
                own.push(rule.record());
            }
            next = rules.try_next().await?;
        }
        each(domain.into_stored(own));
    }
    Ok(())
}

/// Every domain with its rules, in id order.
pub async fn load_all(db: &SqlitePool) -> sqlx::Result<Vec<StoredDomain>> {
    let mut all = Vec::new();
    load_each(db, |stored| all.push(stored)).await?;
    Ok(all)
}

/// One domain with its rules, or None when it does not exist.
pub async fn load(conn: &mut SqliteConnection, id: Uuid) -> sqlx::Result<Option<StoredDomain>> {
    let domain: Option<DomainRow> = sqlx::query_as(concat!(
        "SELECT ",
        domain_columns!(),
        " FROM domains WHERE id = ?"
    ))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(domain) = domain else {
        return Ok(None);
    };
    let rules: Vec<RuleRow> = sqlx::query_as(concat!(
        "SELECT ",
        rule_columns!(),
        " FROM rules WHERE domain_id = ?"
    ))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(domain.into_stored(
        rules.into_iter().map(RuleRow::record).collect(),
    )))
}

/// The project of a domain, or None when it does not exist.
pub async fn project_of(db: &SqlitePool, domain_id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar("SELECT project_id FROM domains WHERE id = ?")
        .bind(domain_id)
        .fetch_optional(db)
        .await
}

/// Starts a write transaction. It takes the write lock at `BEGIN`, so a transaction that reads
/// before it writes waits for other writers instead of failing with `SQLITE_BUSY`.
pub async fn begin_write(
    db: &SqlitePool,
) -> sqlx::Result<sqlx::Transaction<'static, sqlx::Sqlite>> {
    db.begin_with("BEGIN IMMEDIATE").await
}

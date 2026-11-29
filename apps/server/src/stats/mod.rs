//! Hit counters per decision 0006: counted in memory on the redirect path, added to
//! `rule_hits`, `domain_hits` and `unmatched_paths` every 5 seconds and at shutdown, and pruned
//! to 13 months once a day.

mod api;
mod days;

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use apexssl_engine::{Matched, Redirect};
use sqlx::SqlitePool;
use tokio::sync::watch;
use uuid::Uuid;

use crate::state::AppState;

pub use api::routes;
pub use days::{day_of, format_day, parse_day, retention_start};

pub const FLUSH_EVERY: Duration = Duration::from_secs(5);
/// Distinct unmatched paths kept per domain and day.
pub const MAX_PATHS: usize = 1000;
/// Longer unmatched paths count in `unmatched_hits` only.
pub const MAX_PATH_BYTES: usize = 1024;
/// Shards of the in-memory counts, so redirects of different domains rarely share a lock.
const SHARDS: usize = 32;
/// Rows the pruning job deletes per statement.
const PRUNE_BATCH: usize = 1000;

/// Counts since the last flush. Each domain's counts live in one shard, picked by its id.
pub struct Hits {
    shards: Box<[Mutex<Shard>]>,
}

#[derive(Default)]
struct Shard {
    rules: HashMap<(Uuid, i64), u64>,
    domains: HashMap<(Uuid, i64), DomainCounts>,
}

#[derive(Default)]
struct DomainCounts {
    rule: u64,
    default: u64,
    unmatched: u64,
    paths: HashMap<Box<str>, u64>,
}

impl Default for Hits {
    fn default() -> Self {
        Self {
            shards: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }
}

impl Hits {
    /// Counts one answered request at `now`. Called by the redirect listener for every
    /// redirect, never by the URL tester.
    pub fn record(&self, now: i64, redirect: &Redirect<'_>) {
        let day = day_of(now);
        let mut guard = self.shard(redirect.domain_id);
        let shard = &mut *guard;
        let domain = shard.domains.entry((redirect.domain_id, day)).or_default();
        match redirect.matched {
            Matched::Rule { id, .. } => {
                domain.rule += 1;
                *shard.rules.entry((id, day)).or_default() += 1;
            }
            Matched::Default => {
                domain.default += 1;
                let path = &*redirect.normalized_path;
                if path == "/" {
                    return;
                }
                domain.unmatched += 1;
                if let Some(hits) = domain.paths.get_mut(path) {
                    *hits += 1;
                } else if path.len() <= MAX_PATH_BYTES && domain.paths.len() < MAX_PATHS {
                    domain.paths.insert(path.into(), 1);
                }
            }
        }
    }

    fn shard(&self, domain_id: Uuid) -> std::sync::MutexGuard<'_, Shard> {
        // The low bits of a v7 id are random.
        let index = (domain_id.as_u128() % SHARDS as u128) as usize;
        self.shards[index]
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds the counts since the last flush to the database in one transaction. Rows of rules
    /// and domains deleted in the meantime are dropped. When the write fails, its counts are
    /// lost, which 0006 accepts for a crash.
    pub async fn flush(&self, db: &SqlitePool) -> sqlx::Result<()> {
        let shards: Vec<Shard> = self
            .shards
            .iter()
            .map(|shard| std::mem::take(&mut *shard.lock().unwrap_or_else(PoisonError::into_inner)))
            .filter(|shard| !shard.domains.is_empty())
            .collect();
        if shards.is_empty() {
            return Ok(());
        }
        let mut tx = db.begin().await?;
        for shard in &shards {
            for (&(rule_id, day), &hits) in &shard.rules {
                sqlx::query(
                    "INSERT INTO rule_hits (rule_id, day, hits)
                     SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM rules WHERE id = ?1)
                     ON CONFLICT (rule_id, day) DO UPDATE SET hits = hits + excluded.hits",
                )
                .bind(rule_id)
                .bind(day)
                .bind(count(hits))
                .execute(&mut *tx)
                .await?;
            }
            for (&(domain_id, day), domain) in &shard.domains {
                sqlx::query(
                    "INSERT INTO domain_hits (domain_id, day, rule_hits, default_hits, unmatched_hits)
                     SELECT ?1, ?2, ?3, ?4, ?5 WHERE EXISTS (SELECT 1 FROM domains WHERE id = ?1)
                     ON CONFLICT (domain_id, day) DO UPDATE SET
                         rule_hits = rule_hits + excluded.rule_hits,
                         default_hits = default_hits + excluded.default_hits,
                         unmatched_hits = unmatched_hits + excluded.unmatched_hits",
                )
                .bind(domain_id)
                .bind(day)
                .bind(count(domain.rule))
                .bind(count(domain.default))
                .bind(count(domain.unmatched))
                .execute(&mut *tx)
                .await?;
                for (path, &hits) in &domain.paths {
                    // A new path only while the day has fewer than MAX_PATHS.
                    sqlx::query(
                        "INSERT INTO unmatched_paths (domain_id, day, path, hits)
                         SELECT ?1, ?2, ?3, ?4
                         WHERE EXISTS (SELECT 1 FROM domains WHERE id = ?1)
                           AND (EXISTS (SELECT 1 FROM unmatched_paths
                                        WHERE domain_id = ?1 AND day = ?2 AND path = ?3)
                                OR (SELECT count(*) FROM unmatched_paths
                                    WHERE domain_id = ?1 AND day = ?2) < ?5)
                         ON CONFLICT (domain_id, day, path) DO UPDATE SET hits = hits + excluded.hits",
                    )
                    .bind(domain_id)
                    .bind(day)
                    .bind(&**path)
                    .bind(count(hits))
                    .bind(MAX_PATHS as i64)
                    .execute(&mut *tx)
                    .await?;
                }
            }
        }
        tx.commit().await
    }
}

fn count(hits: u64) -> i64 {
    i64::try_from(hits).unwrap_or(i64::MAX)
}

/// Deletes counter rows of days before [`retention_start`] of `today`. Each table is walked in
/// primary key order, one bounded batch per statement, so no other write waits long.
pub async fn prune(db: &SqlitePool, today: i64) -> sqlx::Result<u64> {
    const TABLES: [&str; 3] = [
        "DELETE FROM rule_hits WHERE (rule_id, day) IN (
             SELECT rule_id, day FROM rule_hits WHERE rule_id >= ? AND day < ?
             ORDER BY rule_id, day LIMIT ?)
         RETURNING rule_id",
        "DELETE FROM domain_hits WHERE (domain_id, day) IN (
             SELECT domain_id, day FROM domain_hits WHERE domain_id >= ? AND day < ?
             ORDER BY domain_id, day LIMIT ?)
         RETURNING domain_id",
        "DELETE FROM unmatched_paths WHERE (domain_id, day, path) IN (
             SELECT domain_id, day, path FROM unmatched_paths WHERE domain_id >= ? AND day < ?
             ORDER BY domain_id, day, path LIMIT ?)
         RETURNING domain_id",
    ];
    let before = retention_start(today);
    let mut deleted = 0;
    for sql in TABLES {
        let mut from = Uuid::nil();
        loop {
            let keys: Vec<Uuid> = sqlx::query_scalar(sql)
                .bind(from)
                .bind(before)
                .bind(PRUNE_BATCH as i64)
                .fetch_all(db)
                .await?;
            deleted += keys.len() as u64;
            match keys.iter().max() {
                Some(&last) if keys.len() == PRUNE_BATCH => from = last,
                _ => break,
            }
        }
    }
    Ok(deleted)
}

/// Deletes sessions, ceremony challenges, invites and recovery links that expired at or before
/// `now`. Used and revoked invites go with their expiry, so a dead link can say why until then.
/// Challenges of a deleted invite or link go through the cascade.
pub async fn prune_expired(db: &SqlitePool, now: i64) -> sqlx::Result<u64> {
    let mut deleted = 0;
    for sql in [
        "DELETE FROM sessions WHERE expires_at <= ?",
        "DELETE FROM webauthn_challenges WHERE expires_at <= ?",
        "DELETE FROM invites WHERE expires_at <= ?",
        "DELETE FROM recovery_links WHERE expires_at <= ?",
    ] {
        deleted += sqlx::query(sql)
            .bind(now)
            .execute(db)
            .await?
            .rows_affected();
    }
    Ok(deleted)
}

/// Flushes every 5 seconds and prunes once per day, the first time right at start, until
/// `stopped` turns true. The final flush at shutdown is the caller's, after the redirect
/// listener has drained.
pub async fn run(state: AppState, mut stopped: watch::Receiver<bool>) {
    let mut tick = tokio::time::interval(FLUSH_EVERY);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut pruned = None;
    loop {
        tokio::select! {
            _ = tick.tick() => {}
            _ = stopped.wait_for(|stop| *stop) => return,
        }
        flush(&state).await;
        let today = day_of(state.now());
        if pruned != Some(today) {
            let result = async {
                Ok::<_, sqlx::Error>((
                    prune(&state.db, today).await?,
                    prune_expired(&state.db, state.now()).await?,
                ))
            };
            match result.await {
                Ok((counters, expired)) => {
                    tracing::info!(counters, expired, "pruned old rows");
                    pruned = Some(today);
                }
                Err(error) => tracing::error!(%error, "prune old rows"),
            }
        }
    }
}

/// [`Hits::flush`] with the error logged.
pub async fn flush(state: &AppState) {
    if let Err(error) = state.hits.flush(&state.db).await {
        tracing::error!(%error, "flush hit counters, their counts are lost");
    }
}

/// Hits of a domain per day from `from` to `to`, both included, days without hits as 0.
pub async fn domain_days(
    db: &SqlitePool,
    domain_id: Uuid,
    from: i64,
    to: i64,
) -> sqlx::Result<Vec<u64>> {
    let rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT day, rule_hits + default_hits FROM domain_hits \
         WHERE domain_id = ? AND day BETWEEN ? AND ?",
    )
    .bind(domain_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await?;
    let rows = rows
        .into_iter()
        .map(|(day, hits)| (day, u64::try_from(hits).unwrap_or(0)));
    Ok(days::fill(from, to, rows))
}

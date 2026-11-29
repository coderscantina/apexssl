//! The domain lifecycle worker: DNS checks with backoff, certificate checks by handshake and
//! transfers by TXT record, per `docs/contracts/domain-lifecycle.md`.
//!
//! The worker loop calls [`run_due`]. "Check now" calls [`check_dns`], [`check_cert`] and
//! [`check_transfer`] directly. Every function reads the time from the state's clock.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Context;
use apexssl_protocol::{DnsRecordStatus, DnsRecordType, DomainState, ErrorCode};
use futures_util::{StreamExt, stream};
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;
use uuid::Uuid;

use crate::access::ApiError;
use crate::audit::{self, Actor, Entry};
use crate::dns::{self, Dns, Expected, Verdict};
use crate::domains::cert::{CertProbe, Probe};
use crate::domains::settings;
use crate::redirects::store;
use crate::state::AppState;

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;

/// How often the worker looks for due checks when nothing wakes it.
const TICK: Duration = Duration::from_secs(5);
/// "Check now" runs at most once per domain or transfer in this time.
const MANUAL_INTERVAL: i64 = 10 * SECOND;
/// Rows handled per query of [`run_due`].
const BATCH: i64 = 100;
/// DNS and transfer checks that run at the same time. Lookups wait on the network, so this
/// keeps a recheck of every domain short without flooding the resolvers or the database.
const MAX_CONCURRENT_CHECKS: usize = 16;

pub struct Lifecycle {
    dns: Arc<dyn Dns>,
    certs: Arc<dyn CertProbe>,
    wake: Notify,
    /// Domains with a certificate check running, which can take minutes.
    checking: Mutex<HashSet<Uuid>>,
    /// The last "Check now" per domain or transfer.
    manual: Mutex<HashMap<Uuid, i64>>,
}

impl Lifecycle {
    pub fn new(dns: Arc<dyn Dns>, certs: Arc<dyn CertProbe>) -> Self {
        Self {
            dns,
            certs,
            wake: Notify::new(),
            checking: Mutex::default(),
            manual: Mutex::default(),
        }
    }

    /// Makes the worker look for due checks now, after a write scheduled one.
    pub fn wake(&self) {
        self.wake.notify_one();
    }

    /// Refuses a second "Check now" for the same id within 10 seconds.
    pub fn throttle(&self, id: Uuid, now: i64) -> Result<(), ApiError> {
        let mut manual = self.manual.lock().expect("not poisoned");
        manual.retain(|_, at| now - *at < MANUAL_INTERVAL);
        if manual.contains_key(&id) {
            return Err(ApiError::new(
                ErrorCode::RateLimited,
                "checked less than 10 seconds ago",
            ));
        }
        manual.insert(id, now);
        Ok(())
    }
}

/// When to check DNS again after a check at `now`: every 30 s for the first 10 minutes after
/// the change at `backoff_from`, every 5 minutes up to a day, then hourly.
pub fn next_dns_check(now: i64, backoff_from: i64) -> i64 {
    let elapsed = now - backoff_from;
    let wait = if elapsed < 10 * MINUTE {
        30 * SECOND
    } else if elapsed < DAY {
        5 * MINUTE
    } else {
        HOUR
    };
    now + wait
}

/// Runs the worker until `stopped` turns true.
pub async fn run(state: AppState, mut stopped: watch::Receiver<bool>) {
    loop {
        if let Err(error) = run_due(&state).await {
            tracing::error!(error = format!("{error:#}"), "domain lifecycle");
        }
        tokio::select! {
            _ = state.lifecycle.wake.notified() => {}
            _ = tokio::time::sleep(TICK) => {}
            _ = stopped.wait_for(|stop| *stop) => return,
        }
    }
}

/// Runs every DNS and transfer check that is due, and starts the due certificate checks in the
/// background. Returns the started certificate checks.
pub async fn run_due(state: &AppState) -> anyhow::Result<Vec<JoinHandle<()>>> {
    loop {
        let due: Vec<Uuid> = sqlx::query_scalar(
            "SELECT domain_id FROM domain_checks WHERE dns_next_check_at <= ? \
             ORDER BY dns_next_check_at LIMIT ?",
        )
        .bind(state.now())
        .bind(BATCH)
        .fetch_all(&state.db)
        .await?;
        if due.is_empty() {
            break;
        }
        run_concurrently(due, |id| check_dns(state, id)).await?;
    }
    loop {
        let due: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM domain_transfers WHERE next_check_at <= ? \
             ORDER BY next_check_at LIMIT ?",
        )
        .bind(state.now())
        .bind(BATCH)
        .fetch_all(&state.db)
        .await?;
        if due.is_empty() {
            break;
        }
        let actor = Actor::system();
        run_concurrently(due, |id| check_transfer(state, id, &actor)).await?;
    }

    let due: Vec<Uuid> = sqlx::query_scalar(
        "SELECT domain_id FROM domain_checks WHERE cert_next_check_at <= ? \
         ORDER BY cert_next_check_at",
    )
    .bind(state.now())
    .fetch_all(&state.db)
    .await?;
    let mut started = Vec::new();
    for id in due {
        let fresh = state
            .lifecycle
            .checking
            .lock()
            .expect("not poisoned")
            .insert(id);
        if !fresh {
            continue;
        }
        let state = state.clone();
        started.push(tokio::spawn(async move {
            if let Err(error) = check_cert(&state, id).await {
                tracing::error!(error = format!("{error:#}"), domain = %id, "certificate check");
            }
            state
                .lifecycle
                .checking
                .lock()
                .expect("not poisoned")
                .remove(&id);
        }));
    }
    Ok(started)
}

/// Runs `check` for every id, [`MAX_CONCURRENT_CHECKS`] at a time. A slow check holds back
/// only its own slot. Every check finishes, then the first error is returned.
async fn run_concurrently<T, Fut>(
    ids: Vec<Uuid>,
    check: impl FnMut(Uuid) -> Fut,
) -> anyhow::Result<()>
where
    Fut: Future<Output = anyhow::Result<T>>,
{
    let results: Vec<_> = stream::iter(ids)
        .map(check)
        .buffer_unordered(MAX_CONCURRENT_CHECKS)
        .collect()
        .await;
    results.into_iter().try_for_each(|result| result.map(drop))
}

/// Checks the DNS of one domain, stores what it found and moves the domain between
/// `pending_dns`, `misconfigured` and `issuing`. Returns the domain's state afterwards, None
/// when the domain is gone.
pub async fn check_dns(state: &AppState, domain_id: Uuid) -> anyhow::Result<Option<DomainState>> {
    let row: Option<(String, bool, String, i64)> = sqlx::query_as(
        "SELECT d.name, d.include_www, d.state, c.dns_backoff_from \
         FROM domains d JOIN domain_checks c ON c.domain_id = d.id WHERE d.id = ?",
    )
    .bind(domain_id)
    .fetch_optional(&state.db)
    .await?;
    let Some((name, include_www, current, backoff_from)) = row else {
        return Ok(None);
    };
    let current = DomainState::from_name(&current).context("state column")?;
    let addresses = settings::addresses(&state.db).await?;
    let lookups = dns::lookup_domain(&*state.lifecycle.dns, &name, include_www).await;
    let expected = Expected {
        name: &name,
        include_www,
        ipv4: addresses.ipv4.as_deref(),
        ipv6: addresses.ipv6.as_deref(),
    };
    let evaluation = dns::evaluate(&expected, &lookups);

    let next = match (current, evaluation.verdict) {
        (DomainState::PendingDns | DomainState::Misconfigured, Verdict::Pass) => {
            DomainState::Issuing
        }
        (DomainState::PendingDns | DomainState::Misconfigured, Verdict::Pending) => {
            DomainState::PendingDns
        }
        (DomainState::PendingDns | DomainState::Misconfigured, Verdict::Misconfigured) => {
            DomainState::Misconfigured
        }
        (state, _) => state,
    };
    let now = state.now();
    let changed = next != current;
    let backoff_from = if changed { now } else { backoff_from };
    let next_check = match next {
        DomainState::PendingDns | DomainState::Misconfigured => next_dns_check(now, backoff_from),
        _ => now + DAY,
    };

    let mut tx = store::begin_write(&state.db).await?;
    sqlx::query(
        "UPDATE domain_checks SET dns_ok = ?, dns_checked_at = ?, dns_next_check_at = ?, \
         dns_backoff_from = ?, dns_records = ?, \
         cert_next_check_at = CASE WHEN ? THEN ? ELSE cert_next_check_at END \
         WHERE domain_id = ?",
    )
    .bind(evaluation.verdict == Verdict::Pass)
    .bind(now)
    .bind(next_check)
    .bind(backoff_from)
    .bind(serde_json::to_string(&lookups)?)
    .bind(next == DomainState::Issuing && changed)
    .bind(now)
    .bind(domain_id)
    .execute(&mut *tx)
    .await?;
    if changed {
        set_state(&mut tx, domain_id, next, now).await?;
    }
    tx.commit().await?;
    if changed {
        state.live.refresh(&state.db, domain_id).await?;
        tracing::info!(
            domain = name,
            from = current.as_str(),
            to = next.as_str(),
            "domain state"
        );
    }
    Ok(Some(next))
}

/// Checks the certificates Caddy presents for a domain in `issuing`, `active` or
/// `cert_failed`, and moves it to `active` or `cert_failed`.
pub async fn check_cert(state: &AppState, domain_id: Uuid) -> anyhow::Result<()> {
    let row: Option<(String, bool, String)> =
        sqlx::query_as("SELECT name, include_www, state FROM domains WHERE id = ?")
            .bind(domain_id)
            .fetch_optional(&state.db)
            .await?;
    let Some((name, include_www, current)) = row else {
        return Ok(());
    };
    let current = DomainState::from_name(&current).context("state column")?;
    if !current.allows_tls() {
        sqlx::query("UPDATE domain_checks SET cert_next_check_at = NULL WHERE domain_id = ?")
            .bind(domain_id)
            .execute(&state.db)
            .await?;
        return Ok(());
    }

    let www = format!("www.{name}");
    let names: Vec<&str> = if include_www {
        vec![&name, &www]
    } else {
        vec![&name]
    };
    let started = state.now();
    let certs = &state.lifecycle.certs;
    let probes =
        futures_util::future::join_all(names.iter().map(|name| certs.probe(name, started))).await;
    let now = state.now();

    if probes.contains(&Probe::Unreachable) {
        sqlx::query("UPDATE domain_checks SET cert_next_check_at = ? WHERE domain_id = ?")
            .bind(now + 30 * SECOND)
            .bind(domain_id)
            .execute(&state.db)
            .await?;
        return Ok(());
    }
    let failure = probes.iter().find_map(|probe| match probe {
        Probe::Failed(error) => Some(*error),
        _ => None,
    });
    let earliest = probes
        .iter()
        .filter_map(|probe| match probe {
            Probe::Valid { not_after, issuer } => Some((*not_after, issuer.as_str())),
            _ => None,
        })
        .min_by_key(|(not_after, _)| *not_after);
    let (next, next_check, valid) = match failure {
        None => (DomainState::Active, now + DAY, earliest),
        Some(_) => (DomainState::CertFailed, now + HOUR, None),
    };

    let mut tx = store::begin_write(&state.db).await?;
    sqlx::query(
        "UPDATE domain_checks SET cert_checked_at = ?, cert_next_check_at = ?, \
         cert_not_after = coalesce(?, cert_not_after), cert_issuer = coalesce(?, cert_issuer), \
         cert_error = ? WHERE domain_id = ?",
    )
    .bind(now)
    .bind(next_check)
    .bind(valid.map(|(not_after, _)| not_after))
    .bind(valid.map(|(_, issuer)| issuer))
    .bind(failure.map(|error| error.as_str()))
    .bind(domain_id)
    .execute(&mut *tx)
    .await?;
    let changed = next != current;
    if changed {
        set_state(&mut tx, domain_id, next, now).await?;
    }
    tx.commit().await?;
    if changed {
        state.live.refresh(&state.db, domain_id).await?;
        tracing::info!(
            domain = name,
            from = current.as_str(),
            to = next.as_str(),
            error = failure.map(|e| e.as_str()),
            "domain state"
        );
    }
    Ok(())
}

/// Checks the TXT record of a transfer. When every resolver sees it, the domain moves to the
/// claiming project and the transfer is gone: returns true.
pub async fn check_transfer(
    state: &AppState,
    transfer_id: Uuid,
    actor: &Actor,
) -> anyhow::Result<bool> {
    let row: Option<(Uuid, Uuid, String, i64, String, Uuid)> = sqlx::query_as(
        "SELECT t.domain_id, t.to_project_id, t.token, t.backoff_from, d.name, d.project_id \
         FROM domain_transfers t JOIN domains d ON d.id = t.domain_id WHERE t.id = ?",
    )
    .bind(transfer_id)
    .fetch_optional(&state.db)
    .await?;
    let Some((domain_id, to_project, token, backoff_from, name, from_project)) = row else {
        return Ok(false);
    };
    let answers = state
        .lifecycle
        .dns
        .lookup(&format!("_apexssl.{name}"), DnsRecordType::Txt)
        .await;
    let record = dns::transfer_record(&name, &token, Some(&answers));
    let now = state.now();

    if record.status != DnsRecordStatus::Ok {
        sqlx::query(
            "UPDATE domain_transfers SET checked_at = ?, next_check_at = ?, found = ? WHERE id = ?",
        )
        .bind(now)
        .bind(next_dns_check(now, backoff_from))
        .bind(serde_json::to_string(&answers)?)
        .bind(transfer_id)
        .execute(&state.db)
        .await?;
        return Ok(false);
    }

    let mut tx = store::begin_write(&state.db).await?;
    sqlx::query("UPDATE domains SET project_id = ?, updated_at = ? WHERE id = ?")
        .bind(to_project)
        .bind(now)
        .bind(domain_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM domain_transfers WHERE id = ?")
        .bind(transfer_id)
        .execute(&mut *tx)
        .await?;
    record_move(
        &mut tx,
        now,
        actor,
        domain_id,
        &name,
        from_project,
        to_project,
    )
    .await?;
    tx.commit().await?;
    state.live.refresh(&state.db, domain_id).await?;
    tracing::info!(domain = name, "transfer finished");
    Ok(true)
}

/// The two audit entries of a move: `domain.move_out` in the old project, `domain.move_in`
/// in the new one.
pub async fn record_move(
    conn: &mut sqlx::SqliteConnection,
    at: i64,
    actor: &Actor,
    domain_id: Uuid,
    name: &str,
    from: Uuid,
    to: Uuid,
) -> Result<(), ApiError> {
    for (project, action) in [(from, "domain.move_out"), (to, "domain.move_in")] {
        let entry = Entry::project(project, action, "domain", Some(domain_id), name)
            .domain(domain_id)
            .before(serde_json::json!({ "project_id": from }))
            .after(serde_json::json!({ "project_id": to }));
        audit::record(conn, at, actor, entry).await?;
    }
    Ok(())
}

async fn set_state(
    conn: &mut sqlx::SqliteConnection,
    domain_id: Uuid,
    state: DomainState,
    now: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE domains SET state = ?, state_changed_at = ? WHERE id = ?")
        .bind(state.as_str())
        .bind(now)
        .bind(domain_id)
        .execute(conn)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_off_from_30_seconds_to_5_minutes_to_hourly() {
        let change = 1_000_000;
        assert_eq!(next_dns_check(change, change), change + 30 * SECOND);
        let later = change + 10 * MINUTE;
        assert_eq!(next_dns_check(later, change), later + 5 * MINUTE);
        let much_later = change + DAY;
        assert_eq!(next_dns_check(much_later, change), much_later + HOUR);
    }
}

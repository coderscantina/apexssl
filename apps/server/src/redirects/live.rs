//! The live snapshot: every domain compiled for matching, plus each domain's lifecycle state
//! for the ask endpoint. Requests read it without locks; writes swap in a copy with one domain
//! rebuilt.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Context;
use apexssl_engine::{Outcome, Request, Snapshot};
use apexssl_protocol::DomainState;
use arc_swap::{ArcSwap, Guard};
use sqlx::SqlitePool;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::redirects::store;

pub struct Live {
    view: ArcSwap<View>,
    /// Serializes refreshes, so a slower refresh cannot swap in an older copy of a domain.
    refresh: Mutex<()>,
}

/// One consistent copy of every domain.
#[derive(Clone, Default)]
pub struct View {
    pub snapshot: Snapshot,
    states: HashMap<Uuid, DomainState>,
}

impl View {
    pub fn resolve<'a>(&self, request: &Request<'a>) -> Outcome<'a> {
        self.snapshot.resolve(request)
    }

    /// Whether Caddy may get a certificate for `name`: a domain, or its `www` with
    /// `include_www`, in state `issuing`, `active` or `cert_failed`.
    pub fn tls_allowed(&self, name: &str) -> bool {
        if name.contains(':') {
            return false;
        }
        let request = Request {
            host: name,
            path: "/",
            query: None,
        };
        match self.snapshot.resolve(&request) {
            Outcome::Redirect(redirect) => self
                .states
                .get(&redirect.domain_id)
                .is_some_and(|state| state.allows_tls()),
            Outcome::UnknownHost => false,
        }
    }
}

impl Live {
    /// Builds the snapshot from every domain in the database. A domain that does not build is
    /// logged and left out, so its hosts are unknown until a write rebuilds it.
    pub async fn load(db: &SqlitePool) -> anyhow::Result<Self> {
        let domains = store::load_all(db).await.context("load domains")?;
        let states = domains.iter().map(|d| (d.record.id, d.state)).collect();
        let records: Vec<_> = domains.into_iter().map(|d| d.record).collect();
        let (snapshot, skipped) = Snapshot::build(&records);
        for error in &skipped {
            tracing::error!(%error, "domain left out of the redirect snapshot");
        }
        let view = View { snapshot, states };
        Ok(Self {
            view: ArcSwap::from_pointee(view),
            refresh: Mutex::new(()),
        })
    }

    pub fn view(&self) -> Guard<Arc<View>> {
        self.view.load()
    }

    /// Rebuilds one domain from its committed rows, or drops it when it is gone. Call it after
    /// every committed write to a domain, its rules or its state.
    pub async fn refresh(&self, db: &SqlitePool, domain_id: Uuid) -> anyhow::Result<()> {
        let _serial = self.refresh.lock().await;
        let mut conn = db.acquire().await?;
        let stored = store::load(&mut conn, domain_id).await?;
        let current = self.view.load_full();
        let mut states = current.states.clone();
        let snapshot = match stored {
            Some(stored) => {
                states.insert(domain_id, stored.state);
                current
                    .snapshot
                    .with_domain(&stored.record)
                    .with_context(|| format!("rebuild domain {}", stored.record.name))?
            }
            None => {
                states.remove(&domain_id);
                current.snapshot.without_domain(domain_id)
            }
        };
        self.view.store(Arc::new(View { snapshot, states }));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use apexssl_engine::{DomainRecord, Outcome, Request};

    use super::*;
    use crate::audit::Actor;
    use crate::db;
    use crate::domains::api as domains;

    #[tokio::test]
    async fn starts_without_a_stored_domain_that_does_not_build() {
        let temp = tempfile::tempdir().unwrap();
        let pool = db::open(temp.path()).await.unwrap();
        let project = Uuid::now_v7();
        sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, 'p', 0)")
            .bind(project)
            .execute(&pool)
            .await
            .unwrap();
        let mut tx = store::begin_write(&pool).await.unwrap();
        for name in ["good.example", "broken.example"] {
            let record = DomainRecord {
                id: Uuid::now_v7(),
                name: name.into(),
                include_www: false,
                default_target: "https://t.example/".into(),
                default_status: 301,
                default_keep_path: false,
                default_keep_query: false,
                rules: Vec::new(),
            };
            domains::insert(&mut tx, project, &record, None, &Actor::cli("test"), 0)
                .await
                .unwrap();
        }
        // Written past validation, like rows from an older version: they do not compile together.
        for i in 0..20 {
            sqlx::query(
                "INSERT INTO rules (id, domain_id, kind, source, target, status, keep_query, \
                 position, enabled, created_at, updated_at) SELECT ?, id, 'regex', ?, \
                 'https://t.example/', 301, 0, ?, 1, 0, 0 FROM domains WHERE name = 'broken.example'",
            )
            .bind(Uuid::now_v7())
            .bind(format!(r"/r{i}/\w{{30}}"))
            .bind(i + 1)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();

        let live = Live::load(&pool).await.unwrap();
        let resolve = |host| {
            live.view().resolve(&Request {
                host,
                path: "/",
                query: None,
            })
        };
        assert!(matches!(resolve("good.example"), Outcome::Redirect(_)));
        assert!(matches!(resolve("broken.example"), Outcome::UnknownHost));
    }
}

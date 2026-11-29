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
    /// Builds the snapshot from every domain in the database.
    pub async fn load(db: &SqlitePool) -> anyhow::Result<Self> {
        let domains = store::load_all(db).await.context("load domains")?;
        let records: Vec<_> = domains.iter().map(|d| d.record.clone()).collect();
        let view = View {
            snapshot: Snapshot::build(&records).context("build the redirect snapshot")?,
            states: domains.iter().map(|d| (d.record.id, d.state)).collect(),
        };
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

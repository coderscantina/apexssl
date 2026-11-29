//! Services shared by every request, composed once at startup.

use std::ops::Deref;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::SqlitePool;

use crate::config::Config;
use crate::db;
use crate::dns::{Dns, PublicDns};
use crate::domains::Lifecycle;
use crate::domains::cert::{CertProbe, TlsProbe};
use crate::domains::settings::{self, Addresses};
use crate::identity;
use crate::redirects::Live;
use crate::stats::Hits;

/// The current time in Unix milliseconds. Tests pass their own to move time.
pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

/// The system clock.
pub fn system_clock() -> Clock {
    Arc::new(|| {
        let since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the system clock is after 1970");
        i64::try_from(since_epoch.as_millis()).expect("milliseconds fit in i64")
    })
}

/// What the service talks to besides SQLite. Tests replace each one.
pub struct Services {
    pub clock: Clock,
    pub dns: Arc<dyn Dns>,
    pub certs: Arc<dyn CertProbe>,
}

impl Services {
    /// The real clock, the configured public resolvers and Caddy's TLS listener.
    pub fn system(config: &Config) -> anyhow::Result<Self> {
        Ok(Self {
            clock: system_clock(),
            dns: Arc::new(PublicDns::new(&config.dns_resolvers)?),
            certs: Arc::new(TlsProbe::new(config.caddy_tls_addr)),
        })
    }
}

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

pub struct Inner {
    pub db: SqlitePool,
    pub config: Config,
    pub identity: identity::Settings,
    pub live: Live,
    pub lifecycle: Lifecycle,
    /// Hit counts not yet flushed.
    pub hits: Hits,
    /// Public addresses found at start, offered to the admin for confirmation.
    pub detected: Addresses,
    clock: Clock,
}

impl AppState {
    /// Checks the configuration, opens and migrates the database and builds the redirect
    /// snapshot.
    pub async fn open(config: Config, services: Services) -> anyhow::Result<Self> {
        let identity = identity::Settings::new(&config)?;
        let db = db::open(&config.data_dir).await?;
        let live = Live::load(&db).await?;
        Ok(Self(Arc::new(Inner {
            db,
            config,
            identity,
            live,
            lifecycle: Lifecycle::new(services.dns, services.certs),
            hits: Hits::default(),
            detected: settings::detect(),
            clock: services.clock,
        })))
    }

    /// Unix milliseconds.
    pub fn now(&self) -> i64 {
        (self.clock)()
    }
}

impl Deref for AppState {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.0
    }
}

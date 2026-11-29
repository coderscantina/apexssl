//! Services shared by every request, composed once at startup.

use std::ops::Deref;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::SqlitePool;

use crate::config::Config;
use crate::db;
use crate::identity;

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

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

pub struct Inner {
    pub db: SqlitePool,
    pub config: Config,
    pub identity: identity::Settings,
    clock: Clock,
}

impl AppState {
    /// Checks the configuration, then opens and migrates the database.
    pub async fn open(config: Config, clock: Clock) -> anyhow::Result<Self> {
        let identity = identity::Settings::new(&config)?;
        let db = db::open(&config.data_dir).await?;
        Ok(Self(Arc::new(Inner {
            db,
            config,
            identity,
            clock,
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

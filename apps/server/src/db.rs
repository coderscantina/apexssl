//! The SQLite database in the data directory.

use std::path::Path;
use std::time::Duration;

use anyhow::Context;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

/// File name of the database inside the data directory.
pub const DB_FILE: &str = "apexssl.sqlite";

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens or creates the database in `data_dir` and applies pending migrations.
pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    tokio::fs::create_dir_all(data_dir)
        .await
        .with_context(|| format!("create data directory {}", data_dir.display()))?;
    let path = data_dir.join(DB_FILE);
    let options = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(BUSY_TIMEOUT);
    let pool = SqlitePoolOptions::new()
        .connect_with(options)
        .await
        .with_context(|| format!("open database {}", path.display()))?;
    MIGRATOR.run(&pool).await.context("migrate the database")?;
    Ok(pool)
}

/// Writes a consistent, compact copy of the database to `file`, which must not exist yet.
/// Safe while the server runs.
pub async fn backup(pool: &SqlitePool, file: &Path) -> anyhow::Result<()> {
    anyhow::ensure!(!file.exists(), "{} already exists", file.display());
    let file = file.to_str().context("the backup path is not UTF-8")?;
    sqlx::query("VACUUM INTO ?")
        .bind(file)
        .execute(pool)
        .await
        .with_context(|| format!("write {file}"))?;
    Ok(())
}

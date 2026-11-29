//! `apexssl backup`: a copy of the database, and a refusal to overwrite a file.

mod common;

use std::path::Path;
use std::process::{Command, Output};

fn backup(data_dir: &Path, file: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_apexssl"))
        .arg("backup")
        .arg(file)
        .env("APEXSSL_DATA_DIR", data_dir)
        .output()
        .unwrap()
}

#[tokio::test]
async fn backup_copies_the_database_and_refuses_an_existing_file() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("data");
    common::seed_instance(&data_dir, 1_795_910_400_000).await;
    let file = temp.path().join("copy.sqlite");

    let first = backup(&data_dir, &file);
    assert!(first.status.success(), "{first:?}");
    let pool = sqlx::SqlitePool::connect(&format!("sqlite://{}?mode=ro", file.display()))
        .await
        .unwrap();
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM projects")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(projects, 2);

    let second = backup(&data_dir, &file);
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("already exists"));
}

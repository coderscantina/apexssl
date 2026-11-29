//! `apexssl import nginx` with a bare file name, run from the file's directory as on a host.

mod common;

use std::path::Path;
use std::process::Command;

#[tokio::test]
async fn import_reads_a_bare_file_name_from_the_working_directory() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("data");
    let ([project, _], _) = common::seed_instance(&data_dir, 1_795_910_400_000).await;
    let redirects = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/ops02/redirects");

    let output = Command::new(env!("CARGO_BIN_EXE_apexssl"))
        .current_dir(redirects)
        .args(["import", "nginx", "coderscantina.com.conf", "--dry-run"])
        .args(["--project", &project.to_string(), "--data-dir"])
        .arg(&data_dir)
        .env("APEXSSL_LOG", "warn")
        .env("APEXSSL_PUBLIC_URL", common::PUBLIC_URL)
        .output()
        .unwrap();

    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{printed}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(printed.contains("coderscantina.com: new"), "{printed}");
}

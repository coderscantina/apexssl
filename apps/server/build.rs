//! Sets `APEXSSL_VERSION`, the version `apexssl --version` and `/health` report: the crate
//! version, plus the release commit when the build passes `APEXSSL_GIT_SHA`, e.g.
//! `26.11.29 (1a2b3c4)`.

fn main() {
    println!("cargo:rerun-if-env-changed=APEXSSL_GIT_SHA");
    // `sqlx::migrate!` embeds the files, so a new migration has to rebuild the crate.
    println!("cargo:rerun-if-changed=migrations");
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets CARGO_PKG_VERSION");
    let full = match std::env::var("APEXSSL_GIT_SHA") {
        Ok(sha) if !sha.is_empty() => format!("{version} ({sha})"),
        _ => version,
    };
    println!("cargo:rustc-env=APEXSSL_VERSION={full}");
}

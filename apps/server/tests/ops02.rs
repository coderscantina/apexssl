//! The ops02 fixture end to end: `apexssl import nginx fixtures/ops02/redirects` into a fresh
//! data directory, then every row of `fixtures/ops02/expectations.csv` through the pinned Caddy
//! with `deploy/Caddyfile` in front of `apexssl serve`, compared by final destination
//! (`docs/contracts/redirect-rules.md#ops02-fixture`). Caddy's internal CA replaces Let's
//! Encrypt and requests carry their own SNI and Host, so no DNS is involved. Skipped when
//! `.tools/caddy/caddy` is missing: run `scripts/fetch-caddy.sh` first.

mod common;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use apexssl_server::db;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

/// Headers ops02 adds on the certbot vhosts and ApexSSL leaves out on purpose.
const EXTRA_HEADERS: [&str; 3] = [
    "x-frame-options",
    "x-content-type-options",
    "x-xss-protection",
];
/// Requests in flight at once.
const CONCURRENCY: usize = 16;

/// Kills the process when the test ends, also on a panic.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn free_port() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
}

fn caddy_binary() -> Option<PathBuf> {
    let path = std::env::var_os("APEXSSL_CADDY_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join(".tools/caddy/caddy"));
    path.exists().then_some(path)
}

/// `deploy/Caddyfile` with the test ports, the internal CA and no admin API.
fn caddyfile(
    admin: SocketAddr,
    redirect: SocketAddr,
    internal: SocketAddr,
    http: u16,
    https: u16,
) -> String {
    let shipped = std::fs::read_to_string(root().join("deploy/Caddyfile")).unwrap();
    let globals = format!(
        "{{\n\tadmin off\n\tlocal_certs\n\tskip_install_trust\n\thttp_port {http}\n\thttps_port {https}\n"
    );
    let file = shipped
        .replacen("{\n", &globals, 1)
        .replace("127.0.0.1:8080", &admin.to_string())
        .replace("127.0.0.1:8081", &redirect.to_string())
        .replace("127.0.0.1:8082", &internal.to_string());
    assert_ne!(
        file, shipped,
        "the shipped Caddyfile has the default listener addresses"
    );
    file
}

async fn wait_until_listening(addr: SocketAddr) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while TcpStream::connect(addr).await.is_err() {
        assert!(Instant::now() < deadline, "nothing listens on {addr}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// A fixture URL split as received: nothing is decoded or re-encoded.
struct Target<'a> {
    https: bool,
    host: &'a str,
    /// Path and query.
    target: &'a str,
}

fn split(url: &str) -> Target<'_> {
    let (https, rest) = match url.split_once("://") {
        Some(("https", rest)) => (true, rest),
        Some(("http", rest)) => (false, rest),
        _ => panic!("not an http URL: {url}"),
    };
    let at = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, target) = rest.split_at(at);
    let target = if target.is_empty() { "/" } else { target };
    Target {
        https,
        host,
        target,
    }
}

/// One GET through Caddy. Err when the TLS handshake fails, None when the connection closes
/// without a response.
async fn get(
    http: SocketAddr,
    https: SocketAddr,
    tls: &Arc<ClientConfig>,
    url: &str,
) -> std::io::Result<Option<common::Reply>> {
    let to = split(url);
    let mut raw = Vec::new();
    raw.extend_from_slice(b"GET ");
    raw.extend_from_slice(to.target.as_bytes());
    raw.extend_from_slice(
        format!(
            " HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            to.host
        )
        .as_bytes(),
    );
    if !to.https {
        return Ok(common::send(http, &raw).await);
    }
    let stream = TcpStream::connect(https).await?;
    let name = ServerName::try_from(to.host.to_owned()).unwrap();
    let mut stream = TlsConnector::from(tls.clone())
        .connect(name, stream)
        .await?;
    stream.write_all(&raw).await?;
    let mut response = Vec::new();
    let _ = stream.read_to_end(&mut response).await;
    Ok(common::parse(&response))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    Passed,
    /// ops02 took two hops, http then https on the same host; ApexSSL takes one.
    OneHop,
    /// ops02 sent a bare `?` without a query; ApexSSL drops it.
    NoBareQuestionMark,
    Failed,
}

#[tokio::test]
async fn ops02_answers_every_expectation_through_caddy_after_the_import() {
    let Some(caddy) = caddy_binary() else {
        eprintln!("skipped: no Caddy binary in .tools/caddy, run scripts/fetch-caddy.sh");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("apexssl");
    let now = apexssl_server::state::system_clock()();
    let ([project, _], _) = common::seed_instance(&data_dir, now).await;

    // The import through the CLI, as on the host.
    let import = Command::new(env!("CARGO_BIN_EXE_apexssl"))
        .args(["import", "nginx"])
        .arg(root().join("fixtures/ops02/redirects"))
        .args(["--project", &project.to_string(), "--data-dir"])
        .arg(&data_dir)
        .env("APEXSSL_LOG", "warn")
        .env("APEXSSL_PUBLIC_URL", common::PUBLIC_URL)
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&import.stdout);
    assert!(
        import.status.success(),
        "{printed}\n{}",
        String::from_utf8_lossy(&import.stderr)
    );
    assert!(!printed.contains("refused"), "{printed}");

    // Test setup: every domain already has its certificate due far in the future, so the
    // lifecycle worker leaves them alone and Caddy issues on the first handshake.
    let pool = db::open(&data_dir).await.unwrap();
    let far = i64::MAX / 2;
    let active = sqlx::query("UPDATE domains SET state = 'active'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(active.rows_affected(), 9);
    sqlx::query(
        "UPDATE domain_checks SET dns_ok = 1, dns_next_check_at = ?, cert_next_check_at = ?",
    )
    .bind(far)
    .bind(far)
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;

    let (admin, redirect, internal) = (free_port(), free_port(), free_port());
    let (http, https) = (free_port(), free_port());
    let caddy_home = temp.path().join("caddy");
    std::fs::create_dir_all(&caddy_home).unwrap();
    let file = caddy_home.join("Caddyfile");
    std::fs::write(
        &file,
        caddyfile(admin, redirect, internal, http.port(), https.port()),
    )
    .unwrap();
    let public_url = "https://admin.apexssl.test";
    let _caddy = Running(
        Command::new(&caddy)
            .args(["run", "--adapter", "caddyfile", "--config"])
            .arg(&file)
            .env("HOME", &caddy_home)
            .env("XDG_DATA_HOME", caddy_home.join("data"))
            .env("XDG_CONFIG_HOME", caddy_home.join("config"))
            .env("APEXSSL_PUBLIC_URL", public_url)
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(temp.path().join("caddy.log")).unwrap())
            .spawn()
            .unwrap(),
    );
    let _apexssl = Running(
        Command::new(env!("CARGO_BIN_EXE_apexssl"))
            .arg("serve")
            .env("APEXSSL_DATA_DIR", &data_dir)
            .env("APEXSSL_PUBLIC_URL", public_url)
            .env("APEXSSL_ADMIN_ADDR", admin.to_string())
            .env("APEXSSL_REDIRECT_ADDR", redirect.to_string())
            .env("APEXSSL_INTERNAL_ADDR", internal.to_string())
            .env("APEXSSL_CADDY_TLS_ADDR", https.to_string())
            .env("APEXSSL_DNS_RESOLVERS", "127.0.0.1")
            .env("APEXSSL_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(temp.path().join("apexssl.log")).unwrap())
            .spawn()
            .unwrap(),
    );
    wait_until_listening(https).await;
    wait_until_listening(redirect).await;

    let ca = caddy_home.join("data/caddy/pki/authorities/local/root.crt");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !ca.exists() {
        assert!(Instant::now() < deadline, "Caddy made no internal CA");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_file(&ca).unwrap())
        .unwrap();
    let tls = Arc::new(
        ClientConfig::builder_with_provider(Arc::new(
            tokio_rustls::rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth(),
    );

    let mut reader =
        csv::Reader::from_path(root().join("fixtures/ops02/expectations.csv")).unwrap();
    let rows: Vec<(String, u16, String)> = reader
        .records()
        .map(|record| {
            let record = record.unwrap();
            (
                record[0].to_owned(),
                record[1].parse().unwrap(),
                record[2].to_owned(),
            )
        })
        .collect();
    assert_eq!(rows.len(), 4082);
    let table: HashMap<&str, &str> = rows
        .iter()
        .map(|(url, _, loc)| (url.as_str(), loc.as_str()))
        .collect();
    let fixture_hosts: HashSet<&str> = rows.iter().map(|(url, ..)| split(url).host).collect();

    // ops02's answer and the number of hops to its final destination.
    let destination = |url: &str| {
        let mut location = table[url];
        let mut hops = 1;
        while fixture_hosts.contains(split(location).host) {
            location = table
                .get(location)
                .unwrap_or_else(|| panic!("{url} goes to {location}, which has no row"));
            hops += 1;
        }
        (location.to_owned(), hops)
    };

    // Warm up one certificate per https name, so issuing does not race the replay.
    let names: HashSet<&str> = rows
        .iter()
        .filter(|(url, ..)| url.starts_with("https://"))
        .map(|(url, ..)| split(url).host)
        .collect();
    for name in &names {
        let url = format!("https://{name}/");
        let deadline = Instant::now() + Duration::from_secs(30);
        while !matches!(get(http, https, &tls, &url).await, Ok(Some(_))) {
            assert!(
                Instant::now() < deadline,
                "no certificate for {name}\n{}",
                logs(temp.path())
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    let mut jobs = JoinSet::new();
    let mut answers: BTreeMap<usize, Option<common::Reply>> = BTreeMap::new();
    for (i, (url, ..)) in rows.iter().enumerate() {
        if jobs.len() >= CONCURRENCY {
            let (i, reply) = jobs.join_next().await.unwrap().unwrap();
            answers.insert(i, reply);
        }
        let (url, tls) = (url.clone(), tls.clone());
        jobs.spawn(async move { (i, get(http, https, &tls, &url).await.unwrap()) });
    }
    while let Some(done) = jobs.join_next().await {
        let (i, reply) = done.unwrap();
        answers.insert(i, reply);
    }

    let mut counts: BTreeMap<Verdict, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    for (i, (url, status, _)) in rows.iter().enumerate() {
        let (expected, hops) = destination(url);
        let reply = answers[&i].as_ref();
        let got = reply
            .and_then(|r| r.header("location"))
            .unwrap_or("<no answer>");
        let status_ok = reply.is_some_and(|r| r.status == *status);
        let extra = reply
            .into_iter()
            .flat_map(|r| EXTRA_HEADERS.iter().filter(|h| r.header(h).is_some()))
            .count();
        let verdict = match (status_ok && extra == 0, got == expected) {
            (true, true) if hops > 1 => Verdict::OneHop,
            (true, true) => Verdict::Passed,
            (true, false) if expected.strip_suffix('?') == Some(got) => Verdict::NoBareQuestionMark,
            _ => Verdict::Failed,
        };
        if verdict == Verdict::Failed {
            let status = reply.map_or(0, |r| r.status);
            failures.push(format!("{url}: {status} {got}, ops02 {expected}"));
        }
        *counts.entry(verdict).or_default() += 1;
    }

    // An unknown host gets no certificate over https and a closed connection over http.
    let unknown_https = get(http, https, &tls, "https://unknown.test/").await;
    assert!(
        unknown_https.is_err(),
        "{:?}",
        unknown_https.map(|r| r.map(|r| r.status))
    );
    assert!(
        get(http, https, &tls, "http://unknown.test/")
            .await
            .unwrap()
            .is_none()
    );

    let count = |verdict| counts.get(&verdict).copied().unwrap_or(0);
    eprintln!(
        "ops02 fixture: {} rows passed, {} intended differences ({} in one hop instead of two, \
         {} without a bare ?), {} failed; no response had {}; an unknown host fails the TLS \
         handshake",
        count(Verdict::Passed),
        count(Verdict::OneHop) + count(Verdict::NoBareQuestionMark),
        count(Verdict::OneHop),
        count(Verdict::NoBareQuestionMark),
        count(Verdict::Failed),
        EXTRA_HEADERS.join(", "),
    );
    assert!(
        failures.is_empty(),
        "{} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    // The intended differences of the contract, as the fixture README counts them.
    assert_eq!(count(Verdict::OneHop), 28);
    assert_eq!(count(Verdict::NoBareQuestionMark), 8);
}

/// The end of both processes' logs, for a failure message.
fn logs(dir: &Path) -> String {
    ["apexssl.log", "caddy.log"]
        .iter()
        .map(|name| {
            let log = std::fs::read_to_string(dir.join(name)).unwrap_or_default();
            let tail: Vec<&str> = log.lines().rev().take(20).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            format!("--- {name}\n{}", tail.join("\n"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

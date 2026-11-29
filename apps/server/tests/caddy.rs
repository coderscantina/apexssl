//! Runs the pinned Caddy with `deploy/Caddyfile` in front of `apexssl serve`, both on test
//! ports, with Caddy's internal CA instead of Let's Encrypt and no real DNS. Skipped when
//! `.tools/caddy/caddy` is missing: run `scripts/fetch-caddy.sh` first.

mod common;

use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use apexssl_server::db;
use apexssl_server::domains::cert::CertProbe;
use apexssl_server::domains::cert::{Probe, TlsProbe};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use uuid::Uuid;

const ADMIN_HOST: &str = "admin.apexssl.test";

/// Kills the process when the test ends, also on a panic.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
}

fn caddy_binary() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = std::env::var_os("APEXSSL_CADDY_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(".tools/caddy/caddy"));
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shipped = std::fs::read_to_string(root.join("deploy/Caddyfile")).unwrap();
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

/// One plain request through Caddy's http port. None when the connection closes without a
/// response.
async fn http_get(addr: SocketAddr, host: &str, path: &str) -> Option<common::Reply> {
    let raw = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    common::send(addr, raw.as_bytes()).await
}

/// One request over TLS with `sni` and Caddy's internal root as the only trust anchor.
async fn https_get(
    addr: SocketAddr,
    roots: &Arc<ClientConfig>,
    sni: &str,
    path: &str,
) -> Result<Option<common::Reply>, std::io::Error> {
    let stream = TcpStream::connect(addr).await?;
    let name = ServerName::try_from(sni.to_owned()).unwrap();
    let mut tls = TlsConnector::from(roots.clone())
        .connect(name, stream)
        .await?;
    let raw = format!("GET {path} HTTP/1.1\r\nHost: {sni}\r\nConnection: close\r\n\r\n");
    tls.write_all(raw.as_bytes()).await?;
    let mut response = Vec::new();
    let _ = tls.read_to_end(&mut response).await;
    Ok(common::parse(&response))
}

#[tokio::test]
async fn caddy_issues_certificates_for_known_domains_and_proxies_one_redirect() {
    let Some(caddy) = caddy_binary() else {
        eprintln!("skipped: no Caddy binary in .tools/caddy, run scripts/fetch-caddy.sh");
        return;
    };
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("apexssl");
    let (admin, redirect, internal) = (free_port(), free_port(), free_port());
    let (http, https) = (free_port(), free_port());

    // The domain waits for its certificate; the worker's handshake at start makes Caddy issue
    // it. pending.test has not passed its DNS check.
    let now = apexssl_server::state::system_clock()();
    let ([project, _], session) = common::seed_instance(&data_dir, now).await;
    let pool = db::open(&data_dir).await.unwrap();
    let far = i64::MAX / 2;
    for (name, state, cert_due) in [
        ("example.test", "issuing", 0),
        ("pending.test", "pending_dns", far),
    ] {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO domains (id, project_id, name, include_www, default_target, \
             default_keep_path, state, state_changed_at, created_at, updated_at) \
             VALUES (?, ?, ?, 0, 'https://target.example/home', 1, ?, 0, 0, 0)",
        )
        .bind(id)
        .bind(project)
        .bind(name)
        .bind(state)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO domain_checks (domain_id, dns_ok, dns_next_check_at, dns_backoff_from, \
             cert_next_check_at) VALUES (?, 1, ?, 0, ?)",
        )
        .bind(id)
        .bind(far)
        .bind(cert_due)
        .execute(&pool)
        .await
        .unwrap();
    }
    pool.close().await;

    let caddy_home = temp.path().join("caddy");
    std::fs::create_dir_all(&caddy_home).unwrap();
    let file = caddy_home.join("Caddyfile");
    std::fs::write(
        &file,
        caddyfile(admin, redirect, internal, http.port(), https.port()),
    )
    .unwrap();
    let public_url = format!("https://{ADMIN_HOST}");
    let _caddy = Running(
        Command::new(&caddy)
            .args(["run", "--adapter", "caddyfile", "--config"])
            .arg(&file)
            .env("HOME", &caddy_home)
            .env("XDG_DATA_HOME", caddy_home.join("data"))
            .env("XDG_CONFIG_HOME", caddy_home.join("config"))
            .env("APEXSSL_PUBLIC_URL", &public_url)
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(temp.path().join("caddy.log")).unwrap())
            .spawn()
            .unwrap(),
    );
    wait_until_listening(https).await;
    let _apexssl = Running(
        Command::new(env!("CARGO_BIN_EXE_apexssl"))
            .arg("serve")
            .env("APEXSSL_DATA_DIR", &data_dir)
            .env("APEXSSL_PUBLIC_URL", &public_url)
            .env("APEXSSL_ADMIN_ADDR", admin.to_string())
            .env("APEXSSL_REDIRECT_ADDR", redirect.to_string())
            .env("APEXSSL_INTERNAL_ADDR", internal.to_string())
            .env("APEXSSL_CADDY_TLS_ADDR", https.to_string())
            // No real DNS: nothing is due, and a lookup would fail fast here.
            .env("APEXSSL_DNS_RESOLVERS", "127.0.0.1")
            .env("APEXSSL_LOG", "info,sqlx=warn")
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(temp.path().join("apexssl.log")).unwrap())
            .spawn()
            .unwrap(),
    );
    wait_until_listening(admin).await;

    // The worker's own certificate check turns the domain active.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let raw = format!(
            "GET /api/v1/domains?state=active HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Cookie: apexssl_session={session}\r\n\r\n"
        );
        let page = common::send(admin, raw.as_bytes()).await.unwrap().json();
        if let Some(domain) = page["items"].as_array().and_then(|items| items.first()) {
            assert_eq!(domain["name"], "example.test");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "example.test did not turn active\n{}",
            logs(temp.path())
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // http answers in one hop, without an upgrade to https first.
    let reply = http_get(http, "example.test", "/Some/Path?q=1")
        .await
        .unwrap();
    assert_eq!(reply.status, 301);
    assert_eq!(
        reply.header("location"),
        Some("https://target.example/home/Some/Path")
    );

    // https: a certificate from Caddy's internal CA for the SNI name, then the same redirect.
    let root = caddy_home.join("data/caddy/pki/authorities/local/root.crt");
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_file(&root).unwrap())
        .unwrap();
    let client = Arc::new(
        ClientConfig::builder_with_provider(Arc::new(
            tokio_rustls::rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth(),
    );
    let reply = https_get(https, &client, "example.test", "/x")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reply.status, 301);
    assert_eq!(
        reply.header("location"),
        Some("https://target.example/home/x")
    );
    let probe = TlsProbe::new(https)
        .probe("example.test", apexssl_server::state::system_clock()())
        .await;
    assert!(matches!(probe, Probe::Valid { .. }), "{probe:?}");

    // Unknown hosts are closed over http and get no certificate over https.
    assert!(http_get(http, "unknown.test", "/").await.is_none());
    assert!(
        https_get(https, &client, "unknown.test", "/")
            .await
            .is_err()
    );

    // The ask endpoint gates issuance: no certificate before the DNS check passed.
    assert!(
        https_get(https, &client, "pending.test", "/")
            .await
            .is_err()
    );
    let ask = |name: &str| {
        format!(
            "GET /internal/tls-allowed?domain={name} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        )
    };
    assert_eq!(
        common::send(internal, ask("pending.test").as_bytes())
            .await
            .unwrap()
            .status,
        404
    );
    assert_eq!(
        common::send(internal, ask("example.test").as_bytes())
            .await
            .unwrap()
            .status,
        200
    );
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

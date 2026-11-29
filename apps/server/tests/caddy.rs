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

/// `deploy/Caddyfile` with the test ports and no admin API. `issuer` is the global option that
/// picks the certificate authority.
fn caddyfile(ports: &Ports, issuer: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shipped = std::fs::read_to_string(root.join("deploy/Caddyfile")).unwrap();
    let globals = format!(
        "{{\n\tadmin off\n\t{issuer}\n\tskip_install_trust\n\thttp_port {}\n\thttps_port {}\n",
        ports.http.port(),
        ports.https.port()
    );
    let file = shipped
        .replacen("{\n", &globals, 1)
        .replace("127.0.0.1:8080", &ports.admin.to_string())
        .replace("127.0.0.1:8081", &ports.redirect.to_string())
        .replace("127.0.0.1:8082", &ports.internal.to_string())
        .replace("127.0.0.1:8083", &ports.caddy_log.to_string());
    assert_ne!(
        file, shipped,
        "the shipped Caddyfile has the default listener addresses"
    );
    file
}

struct Ports {
    admin: SocketAddr,
    redirect: SocketAddr,
    internal: SocketAddr,
    caddy_log: SocketAddr,
    http: SocketAddr,
    https: SocketAddr,
}

/// Caddy in front of `apexssl serve`. Both stop when it is dropped.
struct Stack {
    _caddy: Running,
    _apexssl: Running,
    ports: Ports,
    session: String,
    caddy_home: PathBuf,
    temp: tempfile::TempDir,
}

/// Which process starts first.
#[derive(PartialEq)]
enum Order {
    /// The certificate check at start finds Caddy running.
    CaddyFirst,
    /// Caddy's log connection opens at its start. Caddy dials again at most every 10 s, so an
    /// apexssl that starts later misses what Caddy logs in between.
    ApexsslFirst,
}

/// Seeds the domains as (name, state, cert_next_check_at), all with their DNS check passed
/// and none due, then starts Caddy with `issuer` and apexssl.
async fn start(caddy: &Path, issuer: &str, order: Order, domains: &[(&str, &str, i64)]) -> Stack {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("apexssl");
    let ports = Ports {
        admin: free_port(),
        redirect: free_port(),
        internal: free_port(),
        caddy_log: free_port(),
        http: free_port(),
        https: free_port(),
    };

    let now = apexssl_server::state::system_clock()();
    let ([project, _], session) = common::seed_instance(&data_dir, now).await;
    let pool = db::open(&data_dir).await.unwrap();
    let far = i64::MAX / 2;
    for (name, state, cert_due) in domains {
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
    std::fs::write(&file, caddyfile(&ports, issuer)).unwrap();
    let public_url = format!("https://{ADMIN_HOST}");
    let spawn_caddy = || {
        Running(
            Command::new(caddy)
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
        )
    };
    let spawn_apexssl = || {
        Running(
            Command::new(env!("CARGO_BIN_EXE_apexssl"))
                .arg("serve")
                .env("APEXSSL_DATA_DIR", &data_dir)
                .env("APEXSSL_PUBLIC_URL", &public_url)
                .env("APEXSSL_ADMIN_ADDR", ports.admin.to_string())
                .env("APEXSSL_REDIRECT_ADDR", ports.redirect.to_string())
                .env("APEXSSL_INTERNAL_ADDR", ports.internal.to_string())
                .env("APEXSSL_CADDY_LOG_ADDR", ports.caddy_log.to_string())
                .env("APEXSSL_CADDY_TLS_ADDR", ports.https.to_string())
                // No real DNS: nothing is due, and a lookup would fail fast here.
                .env("APEXSSL_DNS_RESOLVERS", "127.0.0.1")
                .env("APEXSSL_LOG", "info,sqlx=warn")
                .stdout(Stdio::null())
                .stderr(std::fs::File::create(temp.path().join("apexssl.log")).unwrap())
                .spawn()
                .unwrap(),
        )
    };
    let (caddy, apexssl) = if order == Order::CaddyFirst {
        let caddy = spawn_caddy();
        wait_until_listening(ports.https).await;
        let apexssl = spawn_apexssl();
        wait_until_listening(ports.admin).await;
        (caddy, apexssl)
    } else {
        let apexssl = spawn_apexssl();
        wait_until_listening(ports.admin).await;
        let caddy = spawn_caddy();
        wait_until_listening(ports.https).await;
        (caddy, apexssl)
    };
    Stack {
        _caddy: caddy,
        _apexssl: apexssl,
        ports,
        session,
        caddy_home,
        temp,
    }
}

impl Stack {
    /// Polls the domain list for up to 30 s until it holds a domain that `found` accepts.
    async fn wait_for_domain(
        &self,
        query: &str,
        what: &str,
        found: impl Fn(&serde_json::Value) -> bool,
    ) -> serde_json::Value {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let raw = format!(
                "GET /api/v1/domains{query} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
                 Cookie: apexssl_session={}\r\n\r\n",
                self.session
            );
            let page = common::send(self.ports.admin, raw.as_bytes())
                .await
                .unwrap()
                .json();
            let items = page["items"].as_array().cloned().unwrap_or_default();
            if let Some(domain) = items.into_iter().find(|domain| found(domain)) {
                return domain;
            }
            assert!(
                Instant::now() < deadline,
                "{what}\n{}",
                logs(self.temp.path())
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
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
    // The domain waits for its certificate; the worker's handshake at start makes Caddy issue
    // it. pending.test has not passed its DNS check.
    let stack = start(
        &caddy,
        "local_certs",
        Order::CaddyFirst,
        &[
            ("example.test", "issuing", 0),
            ("pending.test", "pending_dns", i64::MAX / 2),
        ],
    )
    .await;
    let Ports {
        http,
        https,
        internal,
        ..
    } = stack.ports;
    let caddy_home = &stack.caddy_home;

    // The worker's own certificate check turns the domain active.
    let domain = stack
        .wait_for_domain("?state=active", "example.test did not turn active", |_| {
            true
        })
        .await;
    assert_eq!(domain["name"], "example.test");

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

/// An ACME server that registers any account and refuses every order with a rate limit, the
/// way Let's Encrypt does. It reads no signature.
async fn rate_limiting_acme() -> SocketAddr {
    use axum::http::header::{CONTENT_TYPE, LOCATION};
    use axum::http::{HeaderValue, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::routing::{get, post};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://{addr}");
    let directory = serde_json::json!({
        "newNonce": format!("{base}/nonce"),
        "newAccount": format!("{base}/account"),
        "newOrder": format!("{base}/order"),
        "revokeCert": format!("{base}/revoke"),
        "keyChange": format!("{base}/key"),
    });
    let account = format!("{base}/account/1");
    let router = axum::Router::new()
        .route("/dir", get(move || async move { axum::Json(directory) }))
        .route("/nonce", get(|| async {}).head(|| async {}))
        .route(
            "/account",
            post(move || async move {
                let body = axum::Json(serde_json::json!({ "status": "valid" }));
                (StatusCode::CREATED, [(LOCATION, account)], body)
            }),
        )
        .route(
            "/order",
            post(|| async {
                let problem = serde_json::json!({
                    "type": "urn:ietf:params:acme:error:rateLimited",
                    "detail": "too many certificates (5) already issued for this exact set of identifiers in the last 168h0m0s",
                    "status": 429,
                });
                let body = problem.to_string();
                (StatusCode::TOO_MANY_REQUESTS, [(CONTENT_TYPE, "application/problem+json")], body)
            }),
        )
        .layer(axum::middleware::map_response(|response: Response| async {
            let mut response = response.into_response();
            response
                .headers_mut()
                .insert("replay-nonce", HeaderValue::from_static("bm9uY2U"));
            response
        }));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    addr
}

#[tokio::test]
async fn a_refused_certificate_shows_caddys_reason() {
    let Some(caddy) = caddy_binary() else {
        eprintln!("skipped: no Caddy binary in .tools/caddy, run scripts/fetch-caddy.sh");
        return;
    };
    let acme = rate_limiting_acme().await;
    let stack = start(
        &caddy,
        &format!("acme_ca http://{acme}/dir"),
        Order::ApexsslFirst,
        &[("limited.test", "issuing", i64::MAX / 2)],
    )
    .await;

    // A handshake makes Caddy ask the CA, which refuses. Caddy holds the handshake and
    // retries a minute later, so the state waits for the check's timeout; the reason is
    // stored right away.
    let https = stack.ports.https;
    tokio::spawn(async move {
        TlsProbe::new(https)
            .probe("limited.test", apexssl_server::state::system_clock()())
            .await
    });
    let domain = stack
        .wait_for_domain("", "limited.test is missing", |domain| {
            domain["name"] == "limited.test"
        })
        .await;
    let id = domain["id"].as_str().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let error = loop {
        let raw = format!(
            "GET /api/v1/domains/{id} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Cookie: apexssl_session={}\r\n\r\n",
            stack.session
        );
        let domain = common::send(stack.ports.admin, raw.as_bytes())
            .await
            .unwrap()
            .json();
        let error = domain["certificate"]["issuance_error"].clone();
        if !error.is_null() {
            break error;
        }
        assert!(
            Instant::now() < deadline,
            "no issuance error stored\n{}",
            logs(stack.temp.path())
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    assert_eq!(error["reason"], "rate_limited");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .starts_with("HTTP 429 urn:ietf:params:acme:error:rateLimited - too many"),
        "{error}"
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

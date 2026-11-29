//! A running `apexssl serve` on a temporary data directory with fake DNS, a fake certificate
//! check and a clock the test moves. Requests go over real TCP.
#![allow(dead_code)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use apexssl_protocol::DnsRecordType;
use apexssl_server::config::Config;
use apexssl_server::db;
use apexssl_server::dns::{Answers, BoxFuture, Dns};
use apexssl_server::domains::cert::{CertProbe, Probe};
use apexssl_server::server::Server;
use apexssl_server::state::{AppState, Services};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use uuid::Uuid;

/// The address the instance expects in A records.
pub const IPV4: &str = "203.0.113.7";
pub const PUBLIC_URL: &str = "https://redirects.example.net";

/// Answers per name and type; unknown names have no records. Both resolvers agree unless a
/// test sets them apart.
#[derive(Default)]
pub struct FakeDns(Mutex<HashMap<(String, DnsRecordType), Answers>>);

impl FakeDns {
    pub fn set(&self, name: &str, kind: DnsRecordType, values: &[&str]) {
        let values: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.set_each(name, kind, vec![Some(values.clone()), Some(values)]);
    }

    pub fn set_each(&self, name: &str, kind: DnsRecordType, answers: Answers) {
        self.0
            .lock()
            .unwrap()
            .insert((name.to_owned(), kind), answers);
    }

    /// The records of a domain that points here: apex A and a www CNAME.
    pub fn point_here(&self, name: &str) {
        self.set(name, DnsRecordType::A, &[IPV4]);
        self.set(&format!("www.{name}"), DnsRecordType::Cname, &[name]);
    }
}

impl Dns for FakeDns {
    fn lookup<'a>(&'a self, name: &'a str, kind: DnsRecordType) -> BoxFuture<'a, Answers> {
        let answers = self
            .0
            .lock()
            .unwrap()
            .get(&(name.to_owned(), kind))
            .cloned()
            .unwrap_or_else(|| vec![Some(Vec::new()), Some(Vec::new())]);
        Box::pin(async move { answers })
    }
}

/// Certificate check results per name; unknown names fail the handshake.
#[derive(Default)]
pub struct FakeCerts(Mutex<HashMap<String, Probe>>);

impl FakeCerts {
    pub fn set(&self, name: &str, probe: Probe) {
        self.0.lock().unwrap().insert(name.to_owned(), probe);
    }
}

impl CertProbe for FakeCerts {
    fn probe<'a>(&'a self, name: &'a str, _now: i64) -> BoxFuture<'a, Probe> {
        let probe = self
            .0
            .lock()
            .unwrap()
            .get(name)
            .cloned()
            .unwrap_or(Probe::Failed(apexssl_protocol::CertError::HandshakeFailed));
        Box::pin(async move { probe })
    }
}

/// Unix milliseconds, 2026-11-29 00:00 UTC, moved by the test.
#[derive(Clone)]
pub struct TestClock(Arc<AtomicI64>);

impl TestClock {
    pub fn advance(&self, ms: i64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }

    pub fn now(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub struct TestApp {
    pub admin: SocketAddr,
    pub redirect: SocketAddr,
    pub internal: SocketAddr,
    pub state: AppState,
    pub dns: Arc<FakeDns>,
    pub certs: Arc<FakeCerts>,
    pub clock: TestClock,
    /// Projects of the fixture: two owners' projects.
    pub projects: [Uuid; 2],
    pub data_dir: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    running: Option<JoinHandle<anyhow::Result<()>>>,
    _temp: tempfile::TempDir,
}

pub fn config(data_dir: &Path) -> Config {
    let any_port = "127.0.0.1:0".parse().unwrap();
    Config {
        data_dir: data_dir.to_owned(),
        public_url: Some(PUBLIC_URL.to_owned()),
        admin_addr: any_port,
        redirect_addr: any_port,
        internal_addr: any_port,
        caddy_tls_addr: any_port,
        dns_resolvers: vec!["1.1.1.1".parse().unwrap(), "8.8.8.8".parse().unwrap()],
        invite_ttl_days: 7,
        recovery_ttl_hours: 24,
        web_dir: None,
    }
}

/// Migrates a database in `data_dir` and adds the tables of `0002_identity.sql` that
/// `0003_redirects.sql` references, until that migration is on this branch. Returns two
/// project ids.
pub async fn prepare_database(data_dir: &Path) -> [Uuid; 2] {
    let pool = db::open(data_dir).await.unwrap();
    for sql in [
        "CREATE TABLE IF NOT EXISTS projects (id BLOB PRIMARY KEY, name TEXT NOT NULL, created_at INTEGER NOT NULL) STRICT",
        "CREATE TABLE IF NOT EXISTS users (id BLOB PRIMARY KEY) STRICT",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let projects = [Uuid::now_v7(), Uuid::now_v7()];
    for (id, name) in projects.iter().zip(["Agency", "Client"]) {
        sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, ?, 0)")
            .bind(id)
            .bind(name)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE instance_settings SET public_ipv4 = ?")
        .bind(IPV4)
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    projects
}

impl TestApp {
    pub async fn start() -> Self {
        let _ = tracing_subscriber::fmt()
            .with_env_filter("warn,apexssl_server=info")
            .with_test_writer()
            .try_init();
        let temp = tempfile::tempdir().unwrap();
        let data_dir = temp.path().join("data");
        let projects = prepare_database(&data_dir).await;
        let clock = TestClock(Arc::new(AtomicI64::new(1_795_910_400_000)));
        Self::launch(
            temp,
            data_dir,
            projects,
            Arc::default(),
            Arc::default(),
            clock,
        )
        .await
    }

    async fn launch(
        temp: tempfile::TempDir,
        data_dir: PathBuf,
        projects: [Uuid; 2],
        dns: Arc<FakeDns>,
        certs: Arc<FakeCerts>,
        clock: TestClock,
    ) -> Self {
        let tick = clock.clone();
        let services = Services {
            clock: Arc::new(move || tick.now()),
            dns: dns.clone(),
            certs: certs.clone(),
        };
        let server = Server::bind_with(config(&data_dir), services)
            .await
            .unwrap();
        let (stop, stopped) = oneshot::channel::<()>();
        let admin = server.admin_addr().unwrap();
        let redirect = server.redirect_addr().unwrap();
        let internal = server.internal_addr().unwrap();
        let state = server.state();
        let running = tokio::spawn(server.run(async {
            let _ = stopped.await;
        }));
        Self {
            admin,
            redirect,
            internal,
            state,
            dns,
            certs,
            clock,
            projects,
            data_dir,
            stop: Some(stop),
            running: Some(running),
            _temp: temp,
        }
    }

    pub async fn stop(mut self) {
        self.shut_down().await;
    }

    async fn shut_down(&mut self) {
        self.stop.take().unwrap().send(()).unwrap();
        self.running.take().unwrap().await.unwrap().unwrap();
    }

    /// Stops the server and starts a new one on the same data directory.
    pub async fn restart(mut self) -> Self {
        self.shut_down().await;
        let Self {
            _temp,
            data_dir,
            projects,
            dns,
            certs,
            clock,
            ..
        } = self;
        Self::launch(_temp, data_dir, projects, dns, certs, clock).await
    }

    /// A JSON call on the admin listener.
    pub async fn api(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        let body = body.map(|body| ("application/json", body.to_string().into_bytes()));
        self.call(method, path, body).await
    }

    pub async fn call(&self, method: &str, path: &str, body: Option<(&str, Vec<u8>)>) -> Reply {
        let mut request =
            format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n");
        let bytes = match body {
            Some((content_type, bytes)) => {
                request.push_str(&format!(
                    "Content-Type: {content_type}\r\nContent-Length: {}\r\n",
                    bytes.len()
                ));
                bytes
            }
            None => Vec::new(),
        };
        request.push_str("\r\n");
        let mut raw = request.into_bytes();
        raw.extend(bytes);
        send(self.admin, &raw)
            .await
            .expect("the admin listener answers")
    }

    /// Adds a domain to the first project and returns its id.
    pub async fn add_domain(&self, name: &str) -> Uuid {
        let reply = self
            .api(
                "POST",
                &format!("/api/v1/projects/{}/domains", self.projects[0]),
                Some(serde_json::json!({ "name": name, "default_target": "https://target.example/" })),
            )
            .await;
        assert_eq!(reply.status, 201, "{}", reply.text());
        reply.json()["domain"]["id"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap()
    }

    /// `GET path` on the redirect listener with this `Host`. None when the connection closes
    /// without a response.
    pub async fn redirect(&self, method: &str, host: &str, path: &str) -> Option<Reply> {
        let raw = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        send(self.redirect, raw.as_bytes()).await
    }

    /// The ask endpoint's status for a name.
    pub async fn ask(&self, name: &str) -> u16 {
        let raw = format!(
            "GET /internal/tls-allowed?domain={name} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        );
        send(self.internal, raw.as_bytes()).await.unwrap().status
    }
}

#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    pub head: String,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|_| panic!("JSON body: {}", self.text()))
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Writes one request and reads until the server closes. None when it closed without a byte.
pub async fn send(addr: SocketAddr, raw: &[u8]) -> Option<Reply> {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(raw).await.unwrap();
    let mut response = Vec::new();
    // A reset counts as a close: the redirect listener may drop an unknown host's
    // connection before reading the whole request.
    let _ = stream.read_to_end(&mut response).await;
    parse(&response)
}

pub fn parse(response: &[u8]) -> Option<Reply> {
    if response.is_empty() {
        return None;
    }
    let split = response
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("a full head");
    let head = String::from_utf8(response[..split].to_vec()).unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    Some(Reply {
        status,
        head,
        body: response[split + 4..].to_vec(),
    })
}

impl TestApp {
    /// The domain as the API answers it.
    pub async fn domain(&self, id: Uuid) -> Value {
        let reply = self
            .api("GET", &format!("/api/v1/domains/{id}"), None)
            .await;
        assert_eq!(reply.status, 200, "{}", reply.text());
        reply.json()
    }

    /// Wakes the lifecycle worker and waits up to 5 s until the domain satisfies `done`.
    pub async fn wait_for(&self, id: Uuid, done: impl Fn(&Value) -> bool) -> Value {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            self.state.lifecycle.wake();
            let domain = self.domain(id).await;
            if done(&domain) {
                return domain;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "gave up waiting: {domain:#}"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }
}

pub fn in_state(state: &'static str) -> impl Fn(&Value) -> bool {
    move |domain| domain["state"] == state
}

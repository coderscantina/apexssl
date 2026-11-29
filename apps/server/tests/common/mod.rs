//! Two ways to run the server on a temporary SQLite file with a clock the test moves:
//!
//! - [`App`] calls the admin router directly and has a software authenticator for the
//!   passkey ceremonies.
//! - [`TestApp`] runs `apexssl serve` with fake DNS and a fake certificate check, signed in as
//!   a seeded admin. Requests go over real TCP to all three listeners.

#![allow(dead_code)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use apexssl_protocol::DnsRecordType;
use apexssl_server::access::secret;
use apexssl_server::config::Config;
use apexssl_server::db;
use apexssl_server::dns::{Answers, BoxFuture, Dns};
use apexssl_server::domains::cert::{CertProbe, Probe};
use apexssl_server::server::{Server, admin_router};
use apexssl_server::state::{AppState, Services};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tower::ServiceExt;
use uuid::Uuid;
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::prelude::{
    CreationChallengeResponse, RequestChallengeResponse, Url,
};
use webauthn_authenticator_rs::softpasskey::SoftPasskey;

pub const PUBLIC_URL: &str = "https://admin.apexssl.test";
pub const DAY_MS: i64 = 24 * 60 * 60 * 1000;
/// 2026-11-29, so stored times look real.
const START_MS: i64 = 1_796_000_000_000;
/// The address the instance expects in A records.
pub const IPV4: &str = "203.0.113.7";

pub fn config(data_dir: &Path) -> Config {
    let any_port = "127.0.0.1:0".parse().unwrap();
    Config {
        data_dir: data_dir.to_owned(),
        public_url: PUBLIC_URL.into(),
        allow_http_localhost: false,
        admin_addr: any_port,
        redirect_addr: any_port,
        internal_addr: any_port,
        caddy_log_addr: any_port,
        caddy_tls_addr: any_port,
        dns_resolvers: vec!["1.1.1.1".parse().unwrap(), "8.8.8.8".parse().unwrap()],
        invite_ttl_days: 7,
        recovery_ttl_hours: 24,
        web_dir: None,
    }
}

pub struct App {
    pub state: AppState,
    /// The DNS the lifecycle checks ask.
    pub dns: Arc<FakeDns>,
    router: Router,
    clock: Arc<AtomicI64>,
    _dir: tempfile::TempDir,
}

#[derive(Debug, Clone)]
pub enum Auth {
    None,
    Session(String),
    Bearer(String),
}

#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub body: Value,
    pub set_cookie: Option<String>,
}

impl Answer {
    pub fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or("")
    }

    /// The session the answer's cookie opened.
    pub fn session(&self) -> Auth {
        let cookie = self.set_cookie.as_deref().expect("a Set-Cookie header");
        let value = cookie
            .strip_prefix("apexssl_session=")
            .and_then(|rest| rest.split(';').next())
            .expect("the session cookie");
        Auth::Session(value.to_owned())
    }

    #[track_caller]
    pub fn expect(self, status: u16) -> Value {
        assert_eq!(self.status, status, "{}", self.body);
        self.body
    }
}

/// A seeded user with an open session.
pub struct Seeded {
    pub id: Uuid,
    pub auth: Auth,
}

impl App {
    pub async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let clock = Arc::new(AtomicI64::new(START_MS));
        let now = clock.clone();
        let dns = Arc::new(FakeDns::default());
        let services = Services {
            clock: Arc::new(move || now.load(Ordering::SeqCst)),
            dns: dns.clone(),
            certs: Arc::new(FakeCerts::default()),
        };
        let state = AppState::open(config(&dir.path().join("data")), services)
            .await
            .unwrap();
        Self {
            router: admin_router(state.clone()),
            state,
            dns,
            clock,
            _dir: dir,
        }
    }

    pub fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    /// Sends a request as `auth`. Requests without a bearer token send the `Origin` and marker
    /// header, as the admin UI does.
    pub async fn call(&self, method: &str, path: &str, auth: &Auth, body: Option<Value>) -> Answer {
        let mut request = Request::builder().method(method).uri(path);
        match auth {
            Auth::Bearer(secret) => {
                request = request.header(header::AUTHORIZATION, format!("Bearer {secret}"));
            }
            Auth::Session(token) => {
                request = request.header(header::COOKIE, format!("apexssl_session={token}"));
            }
            Auth::None => {}
        }
        if !matches!(auth, Auth::Bearer(_)) {
            request = request
                .header(header::ORIGIN, PUBLIC_URL)
                .header("x-apexssl-request", "1");
        }
        let body = match body {
            Some(json) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };
        self.send(request.body(body).unwrap()).await
    }

    pub async fn send(&self, request: Request<Body>) -> Answer {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let set_cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .map(|value| value.to_str().unwrap().to_owned());
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| json!(String::from_utf8_lossy(&bytes)))
        };
        Answer {
            status,
            body,
            set_cookie,
        }
    }

    /// A user with a stand-in passkey and an open session, written straight to the database.
    pub async fn user(&self, email: &str, is_admin: bool) -> Seeded {
        seed_user(&self.state.db, self.state.now(), email, is_admin).await
    }

    pub async fn project(&self, name: &str) -> Uuid {
        seed_project(&self.state.db, self.state.now(), name).await
    }

    pub async fn member(&self, project_id: Uuid, user_id: Uuid, role: &str) {
        sqlx::query(
            "INSERT INTO memberships (project_id, user_id, role, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(project_id)
        .bind(user_id)
        .bind(role)
        .bind(self.state.now())
        .execute(&self.state.db)
        .await
        .unwrap();
    }

    /// An API token of `project_id`, answered with its id and bearer secret.
    pub async fn token(&self, project_id: Uuid, role: &str) -> (Uuid, Auth) {
        let id = Uuid::now_v7();
        let raw = secret::new_secret();
        sqlx::query(
            "INSERT INTO api_tokens (id, project_id, name, role, prefix, token_hash, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(project_id)
        .bind(format!("{role} token"))
        .bind(role)
        .bind(format!("apx_{}", &raw[..8]))
        .bind(secret::digest(&raw))
        .bind(self.state.now())
        .execute(&self.state.db)
        .await
        .unwrap();
        (id, Auth::Bearer(format!("apx_{raw}")))
    }

    /// Actions of the audit log, oldest first.
    pub async fn audit_actions(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT action FROM audit_log ORDER BY id")
            .fetch_all(&self.state.db)
            .await
            .unwrap()
    }
}

/// The token in the fragment of an invite or recovery link.
pub fn link_token(url: &str) -> String {
    url.split_once('#').unwrap().1.to_owned()
}

/// A passkey authenticator as a browser would drive it.
///
/// `SoftPasskey` keeps no resident keys, so it refuses `requireResidentKey` and answers
/// sign-ins without a user handle. The test client stands in for a discoverable authenticator:
/// it clears `requireResidentKey` before creating the credential, names the credential in
/// `allowCredentials` at sign-in, and adds the user handle the authenticator would have stored.
/// The user handle is not signed, so everything the server verifies is still real.
pub struct Authenticator {
    soft: SoftPasskey,
    credential: Option<(Vec<u8>, Vec<u8>)>,
}

impl Authenticator {
    pub fn new() -> Self {
        // `true` reports user verification, which a software key cannot do for real.
        Self {
            soft: SoftPasskey::new(true),
            credential: None,
        }
    }

    pub fn register(&mut self, options: &Value) -> Value {
        let mut options = options.clone();
        options["publicKey"]["authenticatorSelection"]["requireResidentKey"] = json!(false);
        let user_handle = URL_SAFE_NO_PAD
            .decode(options["publicKey"]["user"]["id"].as_str().unwrap())
            .unwrap();
        let options: CreationChallengeResponse = serde_json::from_value(options).unwrap();
        let credential = self
            .soft
            .do_registration(Url::parse(PUBLIC_URL).unwrap(), options)
            .unwrap();
        self.credential = Some((credential.raw_id.to_vec(), user_handle));
        serde_json::to_value(credential).unwrap()
    }

    pub fn sign_in(&mut self, options: &Value) -> Value {
        let (credential_id, user_handle) = self.credential.clone().expect("a registered passkey");
        let mut options = options.clone();
        options["publicKey"]["allowCredentials"] =
            json!([{ "type": "public-key", "id": URL_SAFE_NO_PAD.encode(&credential_id) }]);
        let options: RequestChallengeResponse = serde_json::from_value(options).unwrap();
        let credential = self
            .soft
            .do_authentication(Url::parse(PUBLIC_URL).unwrap(), options)
            .unwrap();
        let mut credential = serde_json::to_value(credential).unwrap();
        credential["response"]["userHandle"] = json!(URL_SAFE_NO_PAD.encode(user_handle));
        credential
    }
}

/// Registers the first admin through `apexssl invite --admin` and the invite ceremony.
pub async fn first_admin(app: &App, authenticator: &mut Authenticator) -> Auth {
    let invite = apexssl_server::identity::create_admin_invite(&app.state)
        .await
        .unwrap();
    let token = link_token(&invite.url);
    accept_new(app, authenticator, &token, "admin@example.com").await
}

/// Runs `invites/start` and `invites/finish` for a new user, answering their session.
pub async fn accept_new(
    app: &App,
    authenticator: &mut Authenticator,
    token: &str,
    email: &str,
) -> Auth {
    let ceremony = app
        .call(
            "POST",
            "/api/v1/invites/start",
            &Auth::None,
            Some(json!({ "token": token, "email": email, "name": "New user" })),
        )
        .await
        .expect(200);
    let credential = authenticator.register(&ceremony["options"]);
    let finished = app
        .call(
            "POST",
            "/api/v1/invites/finish",
            &Auth::None,
            Some(json!({
                "challenge_id": ceremony["challenge_id"],
                "credential": credential,
                "passkey_name": "Laptop",
            })),
        )
        .await;
    assert_eq!(finished.status, 201, "{}", finished.body);
    finished.session()
}

/// A user with a stand-in passkey and an open session, written straight to the database.
pub async fn seed_user(db: &SqlitePool, now: i64, email: &str, is_admin: bool) -> Seeded {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO users (id, email, name, is_admin, created_at) VALUES (?, ?, ?, ?, ?)")
        .bind(id)
        .bind(email)
        .bind(email.split('@').next().unwrap())
        .bind(is_admin)
        .bind(now)
        .execute(db)
        .await
        .unwrap();
    let passkey_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO passkeys (id, user_id, credential_id, name, passkey, created_at)
         VALUES (?, ?, ?, 'seeded', '{}', ?)",
    )
    .bind(passkey_id)
    .bind(id)
    .bind(passkey_id.as_bytes().as_slice())
    .bind(now)
    .execute(db)
    .await
    .unwrap();
    let token = secret::new_secret();
    sqlx::query(
        "INSERT INTO sessions (id, token_hash, user_id, passkey_id, created_at, last_seen_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7())
    .bind(secret::digest(&token))
    .bind(id)
    .bind(passkey_id)
    .bind(now)
    .bind(now)
    .bind(now + 30 * DAY_MS)
    .execute(db)
    .await
    .unwrap();
    Seeded {
        id,
        auth: Auth::Session(token),
    }
}

pub async fn seed_project(db: &SqlitePool, now: i64, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, ?, ?)")
        .bind(id)
        .bind(name)
        .bind(now)
        .execute(db)
        .await
        .unwrap();
    id
}

/// Answers per name and type; unknown names have no records. Both resolvers agree unless a
/// test sets them apart. Every lookup waits for the delay, which is zero unless a test sets it.
#[derive(Default)]
pub struct FakeDns {
    records: Mutex<HashMap<(String, DnsRecordType), Answers>>,
    delay: Mutex<std::time::Duration>,
}

impl FakeDns {
    pub fn set_delay(&self, delay: std::time::Duration) {
        *self.delay.lock().unwrap() = delay;
    }

    pub fn set(&self, name: &str, kind: DnsRecordType, values: &[&str]) {
        let values: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.set_each(name, kind, vec![Some(values.clone()), Some(values)]);
    }

    pub fn set_each(&self, name: &str, kind: DnsRecordType, answers: Answers) {
        self.records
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
        let delay = *self.delay.lock().unwrap();
        let answers = self
            .records
            .lock()
            .unwrap()
            .get(&(name.to_owned(), kind))
            .cloned()
            .unwrap_or_else(|| vec![Some(Vec::new()), Some(Vec::new())]);
        Box::pin(async move {
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            answers
        })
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
    /// Where Caddy's log entries go.
    pub caddy_log: SocketAddr,
    pub state: AppState,
    pub dns: Arc<FakeDns>,
    pub certs: Arc<FakeCerts>,
    pub clock: TestClock,
    /// The seeded projects, both without members.
    pub projects: [Uuid; 2],
    /// The seeded admin's session, which every call sends.
    pub session: String,
    pub data_dir: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    running: Option<JoinHandle<anyhow::Result<()>>>,
    _temp: tempfile::TempDir,
}

/// Two projects, an admin with an open session and the public IPv4 address the DNS checks
/// expect, in a migrated database in `data_dir`.
pub async fn seed_instance(data_dir: &Path, now: i64) -> ([Uuid; 2], String) {
    let pool = db::open(data_dir).await.unwrap();
    let projects = [
        seed_project(&pool, now, "Agency").await,
        seed_project(&pool, now, "Client").await,
    ];
    let Auth::Session(session) = seed_user(&pool, now, "admin@example.com", true).await.auth else {
        unreachable!("a seeded user has a session")
    };
    sqlx::query("UPDATE instance_settings SET public_ipv4 = ?")
        .bind(IPV4)
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    (projects, session)
}

impl TestApp {
    pub async fn start() -> Self {
        let _ = tracing_subscriber::fmt()
            .with_env_filter("warn,apexssl_server=info")
            .with_test_writer()
            .try_init();
        let temp = tempfile::tempdir().unwrap();
        let data_dir = temp.path().join("data");
        let clock = TestClock(Arc::new(AtomicI64::new(1_795_910_400_000)));
        let (projects, session) = seed_instance(&data_dir, clock.now()).await;
        Self::launch(
            temp,
            data_dir,
            projects,
            session,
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
        session: String,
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
        let caddy_log = server.caddy_log_addr().unwrap();
        let state = server.state();
        let running = tokio::spawn(server.run(async {
            let _ = stopped.await;
        }));
        Self {
            admin,
            redirect,
            internal,
            caddy_log,
            state,
            dns,
            certs,
            clock,
            projects,
            session,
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
            session,
            dns,
            certs,
            clock,
            ..
        } = self;
        Self::launch(_temp, data_dir, projects, session, dns, certs, clock).await
    }

    /// A JSON call on the admin listener.
    pub async fn api(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        let body = body.map(|body| ("application/json", body.to_string().into_bytes()));
        self.call(method, path, body).await
    }

    /// A call on the admin listener as the seeded admin, with the headers the admin UI sends.
    pub async fn call(&self, method: &str, path: &str, body: Option<(&str, Vec<u8>)>) -> Reply {
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Cookie: apexssl_session={}\r\nOrigin: {PUBLIC_URL}\r\nx-apexssl-request: 1\r\n",
            self.session
        );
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

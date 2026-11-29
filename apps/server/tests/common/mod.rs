//! A server on a temporary SQLite file with a clock the test moves, called through its router,
//! and a software authenticator for the passkey ceremonies.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use apexssl_server::access::secret;
use apexssl_server::config::Config;
use apexssl_server::server::admin_router;
use apexssl_server::state::AppState;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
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

pub struct App {
    pub state: AppState,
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
        let any_port = "127.0.0.1:0".parse().unwrap();
        let config = Config {
            data_dir: dir.path().join("data"),
            public_url: PUBLIC_URL.into(),
            allow_http_localhost: false,
            admin_addr: any_port,
            redirect_addr: any_port,
            internal_addr: any_port,
            web_dir: None,
            invite_ttl_days: 7,
            recovery_ttl_hours: 24,
        };
        let clock = Arc::new(AtomicI64::new(START_MS));
        let now = clock.clone();
        let state = AppState::open(config, Arc::new(move || now.load(Ordering::SeqCst)))
            .await
            .unwrap();
        Self {
            router: admin_router(state.clone()),
            state,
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
        let id = Uuid::now_v7();
        let now = self.state.now();
        sqlx::query(
            "INSERT INTO users (id, email, name, is_admin, created_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(email)
        .bind(email.split('@').next().unwrap())
        .bind(is_admin)
        .bind(now)
        .execute(&self.state.db)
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
        .execute(&self.state.db)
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
        .execute(&self.state.db)
        .await
        .unwrap();
        Seeded {
            id,
            auth: Auth::Session(token),
        }
    }

    pub async fn project(&self, name: &str) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, ?, ?)")
            .bind(id)
            .bind(name)
            .bind(self.state.now())
            .execute(&self.state.db)
            .await
            .unwrap();
        id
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

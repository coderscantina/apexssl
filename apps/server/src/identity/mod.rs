//! Users and how they sign in: passkeys, sessions, invite and recovery links, and the admin's
//! view of users.

mod ceremony;
mod links;
mod passkeys;
mod sessions;
mod users;

pub use links::{create_admin_invite, create_recovery_link};

use std::time::Duration;

use anyhow::{Context as _, bail, ensure};
use apexssl_protocol::{Accent, Account, Me, MeKind, Theme};
use axum::Router;
use axum::http::HeaderValue;
use sqlx::{SqliteConnection, SqliteExecutor};
use url::Url;
use uuid::Uuid;
use webauthn_rs::{Webauthn, WebauthnBuilder};

use crate::access::{ApiError, Principal, SESSION_COOKIE, secret};
use crate::config::Config;
use crate::state::AppState;
use crate::tokens;

/// A session lasts this long from sign-in.
pub const SESSION_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;
const MAX_NAME_CHARS: usize = 64;
const MAX_EMAIL_CHARS: usize = 254;

/// What sign-in needs from the configuration, checked at startup.
pub struct Settings {
    /// The public URL's origin, e.g. `https://redirects.example.com`. Links start with it and
    /// browser writes must send it as `Origin`.
    pub origin: String,
    webauthn: Webauthn,
    secure_cookie: bool,
    invite_ttl_ms: i64,
    recovery_ttl_ms: i64,
}

impl Settings {
    /// Refuses a public URL that is not an https origin with a host name. `http://localhost`
    /// passes only with `allow_http_localhost`, for development and tests.
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let url = Url::parse(&config.public_url).context("APEXSSL_PUBLIC_URL is not a URL")?;
        ensure!(
            url.username().is_empty()
                && url.password().is_none()
                && url.path() == "/"
                && url.query().is_none()
                && url.fragment().is_none(),
            "APEXSSL_PUBLIC_URL must be an origin like https://redirects.example.com, without a path"
        );
        let host = url
            .domain()
            .context("APEXSSL_PUBLIC_URL needs a host name, not an IP address")?;
        match url.scheme() {
            "https" => {}
            "http" if host == "localhost" && config.allow_http_localhost => {}
            "http" if host == "localhost" => {
                bail!("an http://localhost APEXSSL_PUBLIC_URL needs --allow-http-localhost")
            }
            _ => bail!("APEXSSL_PUBLIC_URL must use https"),
        }
        let webauthn = WebauthnBuilder::new(host, &url)
            .and_then(|builder| {
                builder
                    .rp_name("ApexSSL")
                    .timeout(Duration::from_millis(ceremony::CHALLENGE_TTL_MS as u64))
                    .build()
            })
            .context("set up passkeys for APEXSSL_PUBLIC_URL")?;
        Ok(Self {
            origin: url.origin().ascii_serialization(),
            secure_cookie: url.scheme() == "https",
            webauthn,
            invite_ttl_ms: i64::from(config.invite_ttl_days) * 24 * 60 * 60 * 1000,
            recovery_ttl_ms: i64::from(config.recovery_ttl_hours) * 60 * 60 * 1000,
        })
    }

    /// `Set-Cookie` for a new session.
    fn session_cookie(&self, token: &str) -> HeaderValue {
        self.cookie(token, SESSION_TTL_MS / 1000)
    }

    /// `Set-Cookie` that removes the session cookie.
    fn cleared_cookie(&self) -> HeaderValue {
        self.cookie("", 0)
    }

    fn cookie(&self, value: &str, max_age: i64) -> HeaderValue {
        let secure = if self.secure_cookie { "; Secure" } else { "" };
        HeaderValue::try_from(format!(
            "{SESSION_COOKIE}={value}; Max-Age={max_age}; Path=/; HttpOnly; SameSite=Lax{secure}"
        ))
        .expect("a base64url token makes a valid header")
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(sessions::routes())
        .merge(passkeys::routes())
        .merge(links::routes())
        .merge(users::routes())
}

/// Opens a session for a user who just verified `passkey_id`, marks the passkey used, and
/// answers the session's token.
async fn open_session(
    conn: &mut SqliteConnection,
    now: i64,
    user_id: Uuid,
    passkey_id: Uuid,
) -> Result<String, ApiError> {
    let token = secret::new_secret();
    sqlx::query(
        "INSERT INTO sessions (id, token_hash, user_id, passkey_id, created_at, last_seen_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::now_v7())
    .bind(secret::digest(&token))
    .bind(user_id)
    .bind(passkey_id)
    .bind(now)
    .bind(now)
    .bind(now + SESSION_TTL_MS)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE passkeys SET last_used_at = ? WHERE id = ?")
        .bind(now)
        .bind(passkey_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE users SET last_seen_at = ? WHERE id = ?")
        .bind(now)
        .bind(user_id)
        .execute(conn)
        .await?;
    Ok(token)
}

/// The `Me` of a principal.
async fn me(db: impl SqliteExecutor<'_>, principal: &Principal) -> Result<Me, ApiError> {
    Ok(match principal {
        Principal::User(user) => user_me(db, user.id).await?,
        Principal::Token(token) => Me {
            kind: MeKind::Token,
            user: None,
            token: Some(tokens::load(db, token.id).await?),
        },
    })
}

async fn user_me(db: impl SqliteExecutor<'_>, user_id: Uuid) -> Result<Me, ApiError> {
    Ok(Me {
        kind: MeKind::User,
        user: Some(account(db, user_id).await?),
        token: None,
    })
}

async fn account(db: impl SqliteExecutor<'_>, user_id: Uuid) -> Result<Account, ApiError> {
    let row: Option<(String, String, bool, String, String)> =
        sqlx::query_as("SELECT email, name, is_admin, theme, accent FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(db)
            .await?;
    let (email, name, is_admin, theme, accent) = row.ok_or_else(ApiError::not_found)?;
    Ok(Account {
        id: user_id,
        email,
        name,
        is_admin,
        theme: parse_theme(&theme)?,
        accent: parse_accent(&accent)?,
    })
}

/// A trimmed name of 1 to 64 characters without control characters, or 422 on `field`.
pub fn valid_name(field: &str, name: &str) -> Result<String, ApiError> {
    let name = name.trim();
    let chars = name.chars().count();
    if chars == 0 || chars > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(ApiError::validation(
            field,
            "use 1 to 64 characters without control characters",
        ));
    }
    Ok(name.to_owned())
}

/// A trimmed, lowercased email address of at most 254 characters, or 422 on `field`.
pub fn valid_email(field: &str, email: &str) -> Result<String, ApiError> {
    let email = email.trim().to_lowercase();
    let well_formed = email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    }) && !email.chars().any(|c| c.is_whitespace() || c.is_control());
    if !well_formed || email.chars().count() > MAX_EMAIL_CHARS {
        return Err(ApiError::validation(field, "enter an email address"));
    }
    Ok(email)
}

fn db_theme(theme: Theme) -> &'static str {
    match theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    }
}

fn parse_theme(text: &str) -> Result<Theme, ApiError> {
    match text {
        "system" => Ok(Theme::System),
        "light" => Ok(Theme::Light),
        "dark" => Ok(Theme::Dark),
        other => Err(ApiError::internal(format!("unknown theme {other:?}"))),
    }
}

fn db_accent(accent: Accent) -> &'static str {
    match accent {
        Accent::Fuchsia => "fuchsia",
        Accent::Mint => "mint",
    }
}

fn parse_accent(text: &str) -> Result<Accent, ApiError> {
    match text {
        "fuchsia" => Ok(Accent::Fuchsia),
        "mint" => Ok(Accent::Mint),
        other => Err(ApiError::internal(format!("unknown accent {other:?}"))),
    }
}

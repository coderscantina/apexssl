//! Passkey ceremonies with `webauthn-rs`: the state between `start` and `finish` lives in
//! `webauthn_challenges` for at most 5 minutes and is used once.

use apexssl_protocol::Ceremony;
use serde_json::{Value, json};
use sqlx::SqliteConnection;
use uuid::Uuid;
use webauthn_rs::prelude::{
    CredentialID, DiscoverableAuthentication, Passkey, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential,
};

use crate::access::ApiError;
use crate::state::AppState;

/// How long a challenge can be finished.
pub const CHALLENGE_TTL_MS: i64 = 5 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    SignIn,
    AddPasskey,
    Invite,
    Recovery,
}

impl Purpose {
    fn as_str(self) -> &'static str {
        match self {
            Purpose::SignIn => "sign_in",
            Purpose::AddPasskey => "add_passkey",
            Purpose::Invite => "invite",
            Purpose::Recovery => "recovery",
        }
    }
}

/// What a registration is for, kept with its challenge.
#[derive(Debug, Default)]
pub struct Context {
    pub email: Option<String>,
    pub name: Option<String>,
    pub invite_id: Option<Uuid>,
    pub recovery_link_id: Option<Uuid>,
}

/// A taken challenge: verified once, then gone.
#[derive(Debug, sqlx::FromRow)]
pub struct Challenge {
    purpose: String,
    state: String,
    expires_at: i64,
    pub user_id: Option<Uuid>,
    pub email: Option<String>,
    pub name: Option<String>,
    pub invite_id: Option<Uuid>,
    pub recovery_link_id: Option<Uuid>,
}

/// The new user, the signed-in user or the recovering user whose passkey is registered.
pub struct Registrant<'a> {
    pub id: Uuid,
    pub email: &'a str,
    pub name: &'a str,
}

/// Starts registering a discoverable passkey with user verification for `user`.
pub async fn start_registration(
    state: &AppState,
    purpose: Purpose,
    user: Registrant<'_>,
    context: Context,
) -> Result<Ceremony, ApiError> {
    let exclude: Vec<CredentialID> =
        sqlx::query_scalar("SELECT credential_id FROM passkeys WHERE user_id = ?")
            .bind(user.id)
            .fetch_all(&state.db)
            .await?;
    let (options, registration) = state
        .identity
        .webauthn
        .start_passkey_registration(user.id, user.email, user.name, Some(exclude))
        .map_err(ApiError::internal)?;
    let mut options = serde_json::to_value(options).map_err(ApiError::internal)?;
    // webauthn-rs asks for user verification but not for a discoverable credential, and
    // usernameless sign-in finds no other kind.
    options["publicKey"]["authenticatorSelection"]["residentKey"] = json!("required");
    options["publicKey"]["authenticatorSelection"]["requireResidentKey"] = json!(true);
    store(
        state,
        purpose,
        &registration,
        Some(user.id),
        context,
        options,
    )
    .await
}

/// Starts a usernameless sign-in.
pub async fn start_sign_in(state: &AppState) -> Result<Ceremony, ApiError> {
    let (options, authentication) = state
        .identity
        .webauthn
        .start_discoverable_authentication()
        .map_err(ApiError::internal)?;
    let options = serde_json::to_value(options).map_err(ApiError::internal)?;
    store(
        state,
        Purpose::SignIn,
        &authentication,
        None,
        Context::default(),
        options,
    )
    .await
}

async fn store(
    state: &AppState,
    purpose: Purpose,
    ceremony_state: &impl serde::Serialize,
    user_id: Option<Uuid>,
    context: Context,
    options: Value,
) -> Result<Ceremony, ApiError> {
    let now = state.now();
    let id = Uuid::now_v7();
    let ceremony_state = serde_json::to_string(ceremony_state).map_err(ApiError::internal)?;
    let mut tx = state.db.begin().await?;
    // Unfinished ceremonies need no authentication to start, so they are cleared as they go.
    sqlx::query("DELETE FROM webauthn_challenges WHERE expires_at <= ?")
        .bind(now)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO webauthn_challenges
           (id, purpose, state, user_id, email, name, invite_id, recovery_link_id, created_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(purpose.as_str())
    .bind(ceremony_state)
    .bind(user_id)
    .bind(context.email)
    .bind(context.name)
    .bind(context.invite_id)
    .bind(context.recovery_link_id)
    .bind(now)
    .bind(now + CHALLENGE_TTL_MS)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Ceremony {
        challenge_id: id,
        options,
    })
}

/// Removes the challenge and answers it, or 400 `passkey_failed` when it is unknown, used,
/// expired or for another purpose. A challenge is consumed by the first attempt to finish it.
pub async fn take(state: &AppState, id: Uuid, purpose: Purpose) -> Result<Challenge, ApiError> {
    let challenge: Option<Challenge> = sqlx::query_as(
        "DELETE FROM webauthn_challenges WHERE id = ?
         RETURNING purpose, state, expires_at, user_id, email, name, invite_id, recovery_link_id",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    challenge
        .filter(|c| c.purpose == purpose.as_str() && c.expires_at > state.now())
        .ok_or_else(ApiError::passkey_failed)
}

/// Verifies a registration against its challenge and answers the passkey to store.
pub fn finish_registration(
    state: &AppState,
    challenge: &Challenge,
    credential: Value,
) -> Result<Passkey, ApiError> {
    let registration: PasskeyRegistration =
        serde_json::from_str(&challenge.state).map_err(ApiError::internal)?;
    let credential: RegisterPublicKeyCredential =
        serde_json::from_value(credential).map_err(|_| ApiError::passkey_failed())?;
    state
        .identity
        .webauthn
        .finish_passkey_registration(&credential, &registration)
        .map_err(|_| ApiError::passkey_failed())
}

/// Verifies a sign-in: finds the passkey by its credential id, checks that it belongs to the
/// user handle the authenticator answered, and verifies the signature. Answers the user and
/// passkey ids, with the stored passkey updated when its counter or flags moved.
pub async fn finish_sign_in(
    state: &AppState,
    challenge: &Challenge,
    credential: Value,
) -> Result<(Uuid, Uuid), ApiError> {
    let authentication: DiscoverableAuthentication =
        serde_json::from_str(&challenge.state).map_err(ApiError::internal)?;
    let credential: PublicKeyCredential =
        serde_json::from_value(credential).map_err(|_| ApiError::passkey_failed())?;
    let webauthn = &state.identity.webauthn;
    let (user_id, credential_id) = webauthn
        .identify_discoverable_authentication(&credential)
        .map_err(|_| ApiError::passkey_failed())?;
    let row: Option<(Uuid, Uuid, String)> =
        sqlx::query_as("SELECT id, user_id, passkey FROM passkeys WHERE credential_id = ?")
            .bind(credential_id)
            .fetch_optional(&state.db)
            .await?;
    let (passkey_id, owner, stored) = row
        .filter(|(_, owner, _)| *owner == user_id)
        .ok_or_else(ApiError::passkey_failed)?;
    let mut passkey: Passkey = serde_json::from_str(&stored).map_err(ApiError::internal)?;
    let result = webauthn
        .finish_discoverable_authentication_v2(&credential, authentication, &passkey)
        .map_err(|_| ApiError::passkey_failed())?;
    let updated = if passkey.update_credential(&result) == Some(true) {
        Some(serde_json::to_string(&passkey).map_err(ApiError::internal)?)
    } else {
        None
    };
    if let Some(updated) = updated {
        sqlx::query("UPDATE passkeys SET passkey = ? WHERE id = ?")
            .bind(updated)
            .bind(passkey_id)
            .execute(&state.db)
            .await?;
    }
    Ok((owner, passkey_id))
}

/// Stores a verified passkey for `user_id`. A credential that is already registered fails the
/// ceremony.
pub async fn insert_passkey(
    conn: &mut SqliteConnection,
    now: i64,
    user_id: Uuid,
    name: &str,
    passkey: &Passkey,
) -> Result<Uuid, ApiError> {
    let id = Uuid::now_v7();
    let json = serde_json::to_string(passkey).map_err(ApiError::internal)?;
    let inserted = sqlx::query(
        "INSERT INTO passkeys (id, user_id, credential_id, name, passkey, created_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(user_id)
    .bind(passkey.cred_id().as_slice())
    .bind(name)
    .bind(json)
    .bind(now)
    .execute(conn)
    .await;
    match inserted {
        Ok(_) => Ok(id),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Err(ApiError::passkey_failed())
        }
        Err(error) => Err(error.into()),
    }
}

//! Sign-in, sessions, passkeys, invite and recovery links.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{AccessRole, Token};

/// First half of a passkey ceremony.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Ceremony {
    pub challenge_id: Uuid,
    /// The JSON `webauthn-rs` produces: `{ publicKey: ... }` for `navigator.credentials.get`
    /// or `create`.
    #[ts(type = "object")]
    pub options: serde_json::Value,
}

/// Second half of a sign-in ceremony.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CeremonyFinish {
    pub challenge_id: Uuid,
    /// The browser's `PublicKeyCredential` as JSON.
    #[ts(type = "object")]
    pub credential: serde_json::Value,
}

/// Second half of adding a passkey to the signed-in account.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PasskeyFinish {
    pub challenge_id: Uuid,
    #[ts(type = "object")]
    pub credential: serde_json::Value,
    pub name: String,
}

/// Second half of an invite or recovery ceremony.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkFinish {
    pub challenge_id: Uuid,
    #[ts(type = "object")]
    pub credential: serde_json::Value,
    pub passkey_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MeKind {
    User,
    Token,
}

/// Who is calling: a signed-in user or an API token.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Me {
    pub kind: MeKind,
    pub user: Option<Account>,
    pub token: Option<Token>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Accent {
    Fuchsia,
    Mint,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Account {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub is_admin: bool,
    pub theme: Theme,
    pub accent: Accent,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AccountUpdate {
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub theme: Option<Theme>,
    #[serde(default)]
    #[ts(optional)]
    pub accent: Option<Accent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Session {
    pub id: Uuid,
    /// Name of the passkey that opened the session.
    pub passkey_name: String,
    pub created_at: i64,
    pub last_seen_at: i64,
    pub expires_at: i64,
    pub current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Passkey {
    pub id: Uuid,
    pub name: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PasskeyRename {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Invite {
    pub id: Uuid,
    /// null for an instance admin invite.
    pub project_id: Option<Uuid>,
    pub role: AccessRole,
    /// A note on who the link is for. Nothing is sent to it.
    pub email: Option<String>,
    /// Name of the inviting user, null when the link came from `apexssl invite`.
    pub created_by: Option<String>,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct InviteCreated {
    pub invite: Invite,
    /// The link with its token. Answered once.
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct InvitePreview {
    pub role: AccessRole,
    pub project_name: Option<String>,
    pub invited_by: Option<String>,
    pub email: Option<String>,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct LinkCreated {
    pub url: String,
    pub expires_at: i64,
}

/// The project roles an owner can invite to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectInviteRole {
    Owner,
    Manager,
    Editor,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectInviteCreate {
    pub role: ProjectInviteRole,
    #[serde(default)]
    #[ts(optional)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminInviteCreate {
    #[serde(default)]
    #[ts(optional)]
    pub email: Option<String>,
}

/// The token from the fragment of an invite or recovery link.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkToken {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteStart {
    pub token: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct InviteAccepted {
    pub project_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct RecoveryPreview {
    pub email: String,
    pub name: String,
    pub expires_at: i64,
}

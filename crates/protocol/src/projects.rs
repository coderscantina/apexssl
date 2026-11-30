//! Projects, members, API tokens, the audit log and the admin views of users and projects.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// A list answer. Lists that are not paged return everything with `next_cursor: null`.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[schemars(rename = "{T}Page")]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Opaque: pass it back unchanged as `cursor` for the next page. null on the last page.
    pub next_cursor: Option<String>,
}

/// A role in a project. Each role can do everything the roles below it can: a manager adds and
/// removes domains but not people, an owner also manages people and tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Manager,
    Editor,
    Viewer,
}

impl Role {
    /// Whether this role can do what `need` can.
    pub fn at_least(self, need: Role) -> bool {
        fn rank(role: Role) -> u8 {
            match role {
                Role::Viewer => 0,
                Role::Editor => 1,
                Role::Manager => 2,
                Role::Owner => 3,
            }
        }
        rank(self) >= rank(need)
    }
}

/// A project role or instance admin: what an invite grants and what a refusal requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccessRole {
    Owner,
    Manager,
    Editor,
    Viewer,
    Admin,
}

impl From<Role> for AccessRole {
    fn from(role: Role) -> Self {
        match role {
            Role::Owner => Self::Owner,
            Role::Manager => Self::Manager,
            Role::Editor => Self::Editor,
            Role::Viewer => Self::Viewer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    /// The caller's role here. An admin without a membership sees "owner".
    pub role: Role,
    pub domain_count: i64,
    pub created_at: i64,
}

/// Body of creating or renaming a project.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectName {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Member {
    pub user_id: Uuid,
    pub email: String,
    pub name: String,
    pub role: Role,
    pub joined_at: i64,
    pub last_seen_at: Option<i64>,
    pub passkey_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MemberUpdate {
    pub role: Role,
}

/// The roles an API token can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TokenRole {
    Editor,
    Viewer,
}

impl From<TokenRole> for Role {
    fn from(role: TokenRole) -> Self {
        match role {
            TokenRole::Editor => Self::Editor,
            TokenRole::Viewer => Self::Viewer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Token {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub role: TokenRole,
    /// The first 12 characters of the secret, to tell tokens apart.
    pub prefix: String,
    /// Name of the creating user, null once that user is removed.
    pub created_by: Option<String>,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenCreate {
    pub name: String,
    pub role: TokenRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct TokenCreated {
    pub token: Token,
    /// `apx_` and 43 base64url characters, sent as `Authorization: Bearer <secret>`. Answered once.
    pub secret: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    User,
    Token,
    /// A command on the host.
    Cli,
    /// The lifecycle worker.
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct AuditActor {
    pub kind: ActorKind,
    pub id: Option<Uuid>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct AuditTarget {
    pub kind: String,
    pub id: Option<Uuid>,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct AuditEntry {
    pub id: Uuid,
    pub at: i64,
    pub actor: AuditActor,
    /// See the action table of the API contract.
    pub action: String,
    pub target: AuditTarget,
    /// JSON of the changed fields before and after. null on create or delete, and a summary
    /// for bulk writes.
    #[ts(type = "object | null")]
    pub before: Option<serde_json::Value>,
    #[ts(type = "object | null")]
    pub after: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct UserMembership {
    pub project_id: Uuid,
    pub project_name: String,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct AdminUser {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub is_admin: bool,
    pub created_at: i64,
    pub last_seen_at: Option<i64>,
    pub passkey_count: i64,
    pub memberships: Vec<UserMembership>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminUserUpdate {
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct AdminProject {
    pub id: Uuid,
    pub name: String,
    pub created_at: i64,
    pub domain_count: i64,
    pub member_count: i64,
    /// Names of the owners.
    pub owners: Vec<String>,
}

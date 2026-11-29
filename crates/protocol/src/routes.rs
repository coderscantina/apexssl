//! Every route of the API. The server mounts these paths, and the OpenAPI document and the
//! generated TypeScript types cover what [`ALL`] lists.

use schemars::{JsonSchema, Schema, SchemaGenerator};
use ts_rs::TS;

use crate::*;

pub const HEALTH: Route = Route::get(
    "/health",
    "health",
    "Reports that the service is up, and its version.",
)
.returns::<Health>(200);

pub const SESSION_START: Route = Route::post(
    "/api/v1/session/start",
    "sessionStart",
    "Starts a usernameless passkey sign-in.",
)
.returns::<Ceremony>(200);

pub const SESSION_FINISH: Route = Route::post(
    "/api/v1/session/finish",
    "sessionFinish",
    "Finishes a passkey sign-in and sets the session cookie.",
)
.takes::<CeremonyFinish>()
.returns::<Me>(200);

pub const SESSION_GET: Route = Route::get(
    "/api/v1/session",
    "sessionGet",
    "The signed-in user or the API token of the request.",
)
.returns::<Me>(200);

pub const SESSION_END: Route = Route::delete(
    "/api/v1/session",
    "sessionEnd",
    "Signs out and clears the session cookie.",
)
.no_content();

pub const SESSIONS_LIST: Route = Route::get(
    "/api/v1/sessions",
    "sessionsList",
    "The caller's own sessions.",
)
.returns::<Page<Session>>(200);

pub const SESSIONS_REVOKE: Route = Route::delete(
    "/api/v1/sessions/{session_id}",
    "sessionsRevoke",
    "Ends one of the caller's sessions.",
)
.no_content();

pub const ACCOUNT_UPDATE: Route = Route::patch(
    "/api/v1/account",
    "accountUpdate",
    "Changes the caller's name, theme or accent.",
)
.takes::<AccountUpdate>()
.returns::<Account>(200);

pub const PASSKEYS_LIST: Route = Route::get(
    "/api/v1/passkeys",
    "passkeysList",
    "The caller's own passkeys.",
)
.returns::<Page<Passkey>>(200);

pub const PASSKEYS_START: Route = Route::post(
    "/api/v1/passkeys/start",
    "passkeysStart",
    "Starts adding a passkey to the caller's account.",
)
.returns::<Ceremony>(200);

pub const PASSKEYS_FINISH: Route = Route::post(
    "/api/v1/passkeys/finish",
    "passkeysFinish",
    "Finishes adding a passkey.",
)
.takes::<PasskeyFinish>()
.returns::<Passkey>(201);

pub const PASSKEYS_RENAME: Route = Route::patch(
    "/api/v1/passkeys/{passkey_id}",
    "passkeysRename",
    "Renames one of the caller's passkeys.",
)
.takes::<PasskeyRename>()
.returns::<Passkey>(200);

pub const PASSKEYS_REMOVE: Route = Route::delete(
    "/api/v1/passkeys/{passkey_id}",
    "passkeysRemove",
    "Removes a passkey and ends the sessions it opened. The last one stays.",
)
.no_content();

pub const PROJECT_INVITES_LIST: Route = Route::get(
    "/api/v1/projects/{project_id}/invites",
    "projectInvitesList",
    "Pending invites to the project.",
)
.returns::<Page<Invite>>(200);

pub const PROJECT_INVITES_CREATE: Route = Route::post(
    "/api/v1/projects/{project_id}/invites",
    "projectInvitesCreate",
    "Creates an invite link to a project role.",
)
.takes::<ProjectInviteCreate>()
.returns::<InviteCreated>(201);

pub const PROJECT_INVITES_REVOKE: Route = Route::delete(
    "/api/v1/projects/{project_id}/invites/{invite_id}",
    "projectInvitesRevoke",
    "Revokes a pending invite.",
)
.no_content();

pub const ADMIN_INVITES_LIST: Route = Route::get(
    "/api/v1/admin/invites",
    "adminInvitesList",
    "Pending instance admin invites.",
)
.returns::<Page<Invite>>(200);

pub const ADMIN_INVITES_CREATE: Route = Route::post(
    "/api/v1/admin/invites",
    "adminInvitesCreate",
    "Creates an instance admin invite link.",
)
.takes::<AdminInviteCreate>()
.returns::<InviteCreated>(201);

pub const ADMIN_INVITES_REVOKE: Route = Route::delete(
    "/api/v1/admin/invites/{invite_id}",
    "adminInvitesRevoke",
    "Revokes a pending admin invite.",
)
.no_content();

pub const INVITES_LOOKUP: Route = Route::post(
    "/api/v1/invites/lookup",
    "invitesLookup",
    "Shows what an invite link grants.",
)
.takes::<LinkToken>()
.returns::<InvitePreview>(200);

pub const INVITES_START: Route = Route::post(
    "/api/v1/invites/start",
    "invitesStart",
    "Starts registering a new user's passkey from an invite link.",
)
.takes::<InviteStart>()
.returns::<Ceremony>(200);

pub const INVITES_FINISH: Route = Route::post(
    "/api/v1/invites/finish",
    "invitesFinish",
    "Creates the invited user and signs them in.",
)
.takes::<LinkFinish>()
.returns::<Me>(201);

pub const INVITES_ACCEPT: Route = Route::post(
    "/api/v1/invites/accept",
    "invitesAccept",
    "Accepts an invite as the signed-in user.",
)
.takes::<LinkToken>()
.returns::<InviteAccepted>(200);

pub const ADMIN_RECOVERY_LINK: Route = Route::post(
    "/api/v1/admin/users/{user_id}/recovery-link",
    "adminRecoveryLink",
    "Creates a recovery link for a user, replacing an unused one.",
)
.returns::<LinkCreated>(201);

pub const RECOVERY_LOOKUP: Route = Route::post(
    "/api/v1/recovery/lookup",
    "recoveryLookup",
    "Shows whose account a recovery link opens.",
)
.takes::<LinkToken>()
.returns::<RecoveryPreview>(200);

pub const RECOVERY_START: Route = Route::post(
    "/api/v1/recovery/start",
    "recoveryStart",
    "Starts registering a passkey from a recovery link.",
)
.takes::<LinkToken>()
.returns::<Ceremony>(200);

pub const RECOVERY_FINISH: Route = Route::post(
    "/api/v1/recovery/finish",
    "recoveryFinish",
    "Adds the passkey and signs the user in.",
)
.takes::<LinkFinish>()
.returns::<Me>(201);

pub const PROJECTS_LIST: Route = Route::get(
    "/api/v1/projects",
    "projectsList",
    "The caller's projects, every project for an admin, one for a token.",
)
.returns::<Page<Project>>(200);

pub const PROJECTS_CREATE: Route = Route::post(
    "/api/v1/projects",
    "projectsCreate",
    "Creates a project without members.",
)
.takes::<ProjectName>()
.returns::<Project>(201);

pub const PROJECTS_GET: Route = Route::get(
    "/api/v1/projects/{project_id}",
    "projectsGet",
    "One project.",
)
.returns::<Project>(200);

pub const PROJECTS_UPDATE: Route = Route::patch(
    "/api/v1/projects/{project_id}",
    "projectsUpdate",
    "Renames a project.",
)
.takes::<ProjectName>()
.returns::<Project>(200);

pub const PROJECTS_DELETE: Route = Route::delete(
    "/api/v1/projects/{project_id}",
    "projectsDelete",
    "Deletes a project and everything in it.",
)
.no_content();

pub const MEMBERS_LIST: Route = Route::get(
    "/api/v1/projects/{project_id}/members",
    "membersList",
    "The project's members.",
)
.returns::<Page<Member>>(200);

pub const MEMBERS_UPDATE: Route = Route::patch(
    "/api/v1/projects/{project_id}/members/{user_id}",
    "membersUpdate",
    "Changes a member's role. The last owner stays.",
)
.takes::<MemberUpdate>()
.returns::<Member>(200);

pub const MEMBERS_REMOVE: Route = Route::delete(
    "/api/v1/projects/{project_id}/members/{user_id}",
    "membersRemove",
    "Removes a member. The last owner stays.",
)
.no_content();

pub const TOKENS_LIST: Route = Route::get(
    "/api/v1/projects/{project_id}/tokens",
    "tokensList",
    "The project's API tokens.",
)
.returns::<Page<Token>>(200);

pub const TOKENS_CREATE: Route = Route::post(
    "/api/v1/projects/{project_id}/tokens",
    "tokensCreate",
    "Creates an API token. The secret is answered once.",
)
.takes::<TokenCreate>()
.returns::<TokenCreated>(201);

pub const TOKENS_REVOKE: Route = Route::delete(
    "/api/v1/projects/{project_id}/tokens/{token_id}",
    "tokensRevoke",
    "Revokes and deletes an API token.",
)
.no_content();

pub const PROJECT_AUDIT: Route = Route::get(
    "/api/v1/projects/{project_id}/audit",
    "projectAudit",
    "The project's audit log, newest first. Paged, query `domain_id`.",
)
.returns::<Page<AuditEntry>>(200);

pub const ADMIN_AUDIT: Route = Route::get(
    "/api/v1/admin/audit",
    "adminAudit",
    "Audit entries that belong to no project, newest first. Paged.",
)
.returns::<Page<AuditEntry>>(200);

pub const ADMIN_USERS_LIST: Route = Route::get(
    "/api/v1/admin/users",
    "adminUsersList",
    "Every user. Paged, query `q`.",
)
.returns::<Page<AdminUser>>(200);

pub const ADMIN_USERS_GET: Route = Route::get(
    "/api/v1/admin/users/{user_id}",
    "adminUsersGet",
    "One user.",
)
.returns::<AdminUser>(200);

pub const ADMIN_USERS_UPDATE: Route = Route::patch(
    "/api/v1/admin/users/{user_id}",
    "adminUsersUpdate",
    "Grants or removes instance admin. The last admin stays.",
)
.takes::<AdminUserUpdate>()
.returns::<AdminUser>(200);

pub const ADMIN_USERS_REMOVE: Route = Route::delete(
    "/api/v1/admin/users/{user_id}",
    "adminUsersRemove",
    "Removes a user with their sessions, passkeys, memberships and invites.",
)
.no_content();

pub const ADMIN_PROJECTS_LIST: Route = Route::get(
    "/api/v1/admin/projects",
    "adminProjectsList",
    "Every project. Paged, query `q`.",
)
.returns::<Page<AdminProject>>(200);

pub const DOMAINS_LIST: Route = Route::get(
    "/api/v1/domains",
    "domainsList",
    "The domains of every project the caller sees, those that need attention first.",
)
.returns::<Page<DomainSummary>>(200);

pub const PROJECT_DOMAINS_LIST: Route = Route::get(
    "/api/v1/projects/{project_id}/domains",
    "projectDomainsList",
    "The domains of one project, those that need attention first.",
)
.returns::<Page<DomainSummary>>(200);

pub const PROJECT_DOMAINS_CREATE: Route = Route::post(
    "/api/v1/projects/{project_id}/domains",
    "projectDomainsCreate",
    "Adds a domain, or starts a transfer when another project holds it.",
)
.takes::<DomainCreate>()
.returns::<DomainOrTransfer>(201);

pub const DOMAINS_GET: Route = Route::get(
    "/api/v1/domains/{domain_id}",
    "domainsGet",
    "One domain with its DNS and certificate state.",
)
.returns::<Domain>(200);

pub const DOMAINS_UPDATE: Route = Route::patch(
    "/api/v1/domains/{domain_id}",
    "domainsUpdate",
    "Changes a domain's default target or its www setting.",
)
.takes::<DomainUpdate>()
.returns::<Domain>(200);

pub const DOMAINS_REMOVE: Route = Route::delete(
    "/api/v1/domains/{domain_id}",
    "domainsRemove",
    "Removes a domain with its rules, counters and transfers.",
)
.no_content();

pub const DOMAINS_CHECK: Route = Route::post(
    "/api/v1/domains/{domain_id}/check",
    "domainsCheck",
    "Runs one DNS check, and one certificate check once DNS passed.",
)
.returns::<Domain>(200);

pub const DOMAINS_MOVE: Route = Route::post(
    "/api/v1/domains/{domain_id}/move",
    "domainsMove",
    "Moves a domain to another project.",
)
.takes::<DomainMove>()
.returns::<Domain>(200);

pub const DOMAINS_TEST: Route = Route::post(
    "/api/v1/domains/{domain_id}/test",
    "domainsTest",
    "Answers a URL from the live snapshot without counting a hit.",
)
.takes::<TestRequest>()
.returns::<TestResult>(200);

pub const TRANSFERS_LIST: Route = Route::get(
    "/api/v1/projects/{project_id}/transfers",
    "transfersList",
    "Transfers the project started and transfers of its domains.",
)
.returns::<Page<Transfer>>(200);

pub const TRANSFERS_CHECK: Route = Route::post(
    "/api/v1/projects/{project_id}/transfers/{transfer_id}/check",
    "transfersCheck",
    "Checks the TXT record of a transfer and moves the domain once it resolves.",
)
.returns::<DomainOrTransfer>(200);

pub const TRANSFERS_CANCEL: Route = Route::delete(
    "/api/v1/projects/{project_id}/transfers/{transfer_id}",
    "transfersCancel",
    "Cancels a transfer.",
)
.no_content();

pub const RULES_LIST: Route = Route::get(
    "/api/v1/domains/{domain_id}/rules",
    "rulesList",
    "The rules of a domain.",
)
.returns::<Page<Rule>>(200);

pub const RULES_CREATE: Route = Route::post(
    "/api/v1/domains/{domain_id}/rules",
    "rulesCreate",
    "Adds a rule. A regex rule goes last.",
)
.takes::<RuleInput>()
.returns::<Rule>(201);

pub const RULES_REPLACE: Route = Route::put(
    "/api/v1/domains/{domain_id}/rules",
    "rulesReplace",
    "Replaces the whole rule set, from JSON or CSV. Query dry_run previews it.",
)
.takes::<RuleSet>()
.returns::<ReplaceResult>(200);

pub const RULES_EXPORT: Route = Route::get(
    "/api/v1/domains/{domain_id}/rules.csv",
    "rulesExport",
    "The rules and default of a domain as CSV.",
);

pub const RULES_ORDER: Route = Route::put(
    "/api/v1/domains/{domain_id}/rules/order",
    "rulesOrder",
    "Sets the order of the regex rules.",
)
.takes::<RuleOrder>()
.no_content();

pub const RULES_GET: Route = Route::get(
    "/api/v1/domains/{domain_id}/rules/{rule_id}",
    "rulesGet",
    "One rule.",
)
.returns::<Rule>(200);

pub const RULES_UPDATE: Route = Route::patch(
    "/api/v1/domains/{domain_id}/rules/{rule_id}",
    "rulesUpdate",
    "Changes a rule.",
)
.takes::<RulePatch>()
.returns::<Rule>(200);

pub const RULES_DELETE: Route = Route::delete(
    "/api/v1/domains/{domain_id}/rules/{rule_id}",
    "rulesDelete",
    "Deletes a rule.",
)
.no_content();

pub const STATS_DOMAIN: Route = Route::get(
    "/api/v1/domains/{domain_id}/stats",
    "statsDomain",
    "Hits of a domain per day. Query `from` and `to`, by default the last 30 days.",
)
.returns::<DomainStats>(200);

pub const STATS_RULE: Route = Route::get(
    "/api/v1/domains/{domain_id}/rules/{rule_id}/stats",
    "statsRule",
    "Hits of a rule per day. Query `from` and `to`, by default the last 30 days.",
)
.returns::<RuleStats>(200);

pub const STATS_UNMATCHED: Route = Route::get(
    "/api/v1/domains/{domain_id}/unmatched",
    "statsUnmatched",
    "Paths the default target answered, most hits first. Paged, query `from` and `to`.",
)
.returns::<Page<UnmatchedPath>>(200);

pub const ADMIN_SETTINGS_GET: Route = Route::get(
    "/api/v1/admin/settings",
    "adminSettingsGet",
    "The instance settings.",
)
.returns::<Settings>(200);

pub const ADMIN_SETTINGS_UPDATE: Route = Route::patch(
    "/api/v1/admin/settings",
    "adminSettingsUpdate",
    "Sets the public addresses DNS checks expect.",
)
.takes::<SettingsUpdate>()
.returns::<Settings>(200);

pub const ALL: &[Route] = &[
    HEALTH,
    SESSION_START,
    SESSION_FINISH,
    SESSION_GET,
    SESSION_END,
    SESSIONS_LIST,
    SESSIONS_REVOKE,
    ACCOUNT_UPDATE,
    PASSKEYS_LIST,
    PASSKEYS_START,
    PASSKEYS_FINISH,
    PASSKEYS_RENAME,
    PASSKEYS_REMOVE,
    PROJECT_INVITES_LIST,
    PROJECT_INVITES_CREATE,
    PROJECT_INVITES_REVOKE,
    ADMIN_INVITES_LIST,
    ADMIN_INVITES_CREATE,
    ADMIN_INVITES_REVOKE,
    INVITES_LOOKUP,
    INVITES_START,
    INVITES_FINISH,
    INVITES_ACCEPT,
    ADMIN_RECOVERY_LINK,
    RECOVERY_LOOKUP,
    RECOVERY_START,
    RECOVERY_FINISH,
    PROJECTS_LIST,
    PROJECTS_CREATE,
    PROJECTS_GET,
    PROJECTS_UPDATE,
    PROJECTS_DELETE,
    MEMBERS_LIST,
    MEMBERS_UPDATE,
    MEMBERS_REMOVE,
    TOKENS_LIST,
    TOKENS_CREATE,
    TOKENS_REVOKE,
    PROJECT_AUDIT,
    ADMIN_AUDIT,
    ADMIN_USERS_LIST,
    ADMIN_USERS_GET,
    ADMIN_USERS_UPDATE,
    ADMIN_USERS_REMOVE,
    ADMIN_PROJECTS_LIST,
    DOMAINS_LIST,
    PROJECT_DOMAINS_LIST,
    PROJECT_DOMAINS_CREATE,
    DOMAINS_GET,
    DOMAINS_UPDATE,
    DOMAINS_REMOVE,
    DOMAINS_CHECK,
    DOMAINS_MOVE,
    DOMAINS_TEST,
    TRANSFERS_LIST,
    TRANSFERS_CHECK,
    TRANSFERS_CANCEL,
    RULES_LIST,
    RULES_CREATE,
    RULES_REPLACE,
    RULES_EXPORT,
    RULES_ORDER,
    RULES_GET,
    RULES_UPDATE,
    RULES_DELETE,
    STATS_DOMAIN,
    STATS_RULE,
    STATS_UNMATCHED,
    ADMIN_SETTINGS_GET,
    ADMIN_SETTINGS_UPDATE,
];

/// Types every client needs that no route names, such as the error body.
pub const SHARED: &[TypeInfo] = &[TypeInfo::of::<ErrorBody>()];

pub struct Route {
    pub method: Method,
    /// In axum and OpenAPI syntax, with parameters as `{name}`.
    pub path: &'static str,
    pub operation_id: &'static str,
    pub summary: &'static str,
    /// Type of the JSON request body.
    pub request: Option<TypeInfo>,
    /// Status of a successful answer: 200, 201 or 204.
    pub status: u16,
    /// Type of the JSON body of a successful answer. None with 204.
    pub response: Option<TypeInfo>,
}

impl Route {
    const fn new(
        method: Method,
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self {
            method,
            path,
            operation_id,
            summary,
            request: None,
            status: 200,
            response: None,
        }
    }

    pub const fn get(
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self::new(Method::Get, path, operation_id, summary)
    }

    pub const fn post(
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self::new(Method::Post, path, operation_id, summary)
    }

    pub const fn put(
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self::new(Method::Put, path, operation_id, summary)
    }

    pub const fn patch(
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self::new(Method::Patch, path, operation_id, summary)
    }

    pub const fn delete(
        path: &'static str,
        operation_id: &'static str,
        summary: &'static str,
    ) -> Self {
        Self::new(Method::Delete, path, operation_id, summary)
    }

    /// A JSON request body of type `T`.
    pub const fn takes<T: TS + JsonSchema + 'static>(mut self) -> Self {
        self.request = Some(TypeInfo::of::<T>());
        self
    }

    /// A JSON answer of type `T` with `status`.
    pub const fn returns<T: TS + JsonSchema + 'static>(mut self, status: u16) -> Self {
        self.status = status;
        self.response = Some(TypeInfo::of::<T>());
        self
    }

    /// A 204 answer without a body.
    pub const fn no_content(mut self) -> Self {
        self.status = 204;
        self.response = None;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    /// The key of this method in an OpenAPI path item.
    pub(crate) fn openapi_key(self) -> &'static str {
        match self {
            Method::Get => "get",
            Method::Post => "post",
            Method::Put => "put",
            Method::Patch => "patch",
            Method::Delete => "delete",
        }
    }
}

/// How the exporter reaches one wire type.
#[derive(Clone, Copy)]
pub struct TypeInfo {
    pub(crate) export: fn(&ts_rs::Config) -> Result<(), ts_rs::ExportError>,
    pub(crate) schema: fn(&mut SchemaGenerator) -> Schema,
}

impl TypeInfo {
    pub const fn of<T: TS + JsonSchema + 'static>() -> Self {
        Self {
            export: T::export_all,
            schema: SchemaGenerator::subschema_for::<T>,
        }
    }
}

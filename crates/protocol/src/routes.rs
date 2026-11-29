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
    ADMIN_SETTINGS_GET,
    ADMIN_SETTINGS_UPDATE,
];

/// Types every client needs that no route names, such as the error body.
pub const SHARED: &[TypeInfo] = &[];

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

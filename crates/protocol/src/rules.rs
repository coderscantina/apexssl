use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    Exact,
    Prefix,
    Regex,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Rule {
    pub id: Uuid,
    pub domain_id: Uuid,
    pub kind: RuleKind,
    pub source: String,
    pub target: String,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub status: u16,
    pub keep_query: bool,
    /// 1, 2, 3 ... among the regex rules of the domain. 0 on exact and prefix rules.
    pub position: i64,
    pub enabled: bool,
    /// Hits in the `from` to `to` range of the request, by default the last 30 days.
    pub hits: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleInput {
    pub kind: RuleKind,
    pub source: String,
    pub target: String,
    /// Defaults to 301.
    #[serde(default)]
    #[ts(optional, type = "301 | 302 | 307 | 308")]
    pub status: Option<u16>,
    /// Defaults to false.
    #[serde(default)]
    #[ts(optional)]
    pub keep_query: Option<bool>,
    /// Defaults to true.
    #[serde(default)]
    #[ts(optional)]
    pub enabled: Option<bool>,
}

/// Changes only the fields it names.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RulePatch {
    #[serde(default)]
    #[ts(optional)]
    pub kind: Option<RuleKind>,
    #[serde(default)]
    #[ts(optional)]
    pub source: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub target: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "301 | 302 | 307 | 308")]
    pub status: Option<u16>,
    #[serde(default)]
    #[ts(optional)]
    pub keep_query: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub enabled: Option<bool>,
}

/// The whole rule set of a domain, for `PUT .../rules`.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    /// Left out: the domain's default stays as it is.
    #[serde(default)]
    #[ts(optional)]
    pub default: Option<RuleSetDefault>,
    /// Regex rules get their position from their order here.
    pub rules: Vec<RuleInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleSetDefault {
    pub target: String,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub status: u16,
    pub keep_path: bool,
    pub keep_query: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct ReplaceResult {
    pub dry_run: bool,
    pub added: u32,
    pub changed: u32,
    pub removed: u32,
    pub unchanged: u32,
    pub default_changed: bool,
    /// The first 1,000 differences.
    pub changes: Vec<RuleChange>,
    pub changes_truncated: bool,
    /// Only on a dry run of an invalid body: up to 100 problems. A real write answers 422 with
    /// the first.
    pub errors: Vec<FieldProblem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct RuleChange {
    pub change: ChangeKind,
    pub kind: RuleKind,
    pub source: String,
    pub before: Option<RuleValues>,
    pub after: Option<RuleValues>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
}

/// A rule's values besides its kind and source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
pub struct RuleValues {
    pub target: String,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub status: u16,
    pub keep_query: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct FieldProblem {
    pub field: String,
    pub message: String,
}

/// The ids of every regex rule of a domain, in their new order.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleOrder {
    pub rule_ids: Vec<Uuid>,
}

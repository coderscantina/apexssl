use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Hits of a domain per day. Days are `YYYY-MM-DD` in UTC, `from` and `to` included.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainStats {
    pub from: String,
    pub to: String,
    /// One entry per day of the range, days without hits included.
    pub days: Vec<DomainDay>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainDay {
    pub day: String,
    /// Answers from a rule.
    pub rule_hits: u64,
    /// Answers from the default target.
    pub default_hits: u64,
    /// The part of `default_hits` whose path was not `/`, paths beyond the daily cap included.
    pub unmatched_hits: u64,
}

/// Hits of a rule per day.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct RuleStats {
    pub from: String,
    pub to: String,
    /// One entry per day of the range, days without hits included.
    pub days: Vec<RuleDay>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct RuleDay {
    pub day: String,
    pub hits: u64,
}

/// A normalized path the default target answered, with its hits in the range.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct UnmatchedPath {
    pub path: String,
    pub hits: u64,
    /// The last day of the range with a hit on this path.
    pub last_day: String,
}

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A list answer. Lists that are not paged return everything with `next_cursor: null`.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[schemars(rename = "{T}Page")]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Pass as `cursor` for the next page. null on the last page.
    pub next_cursor: Option<String>,
}

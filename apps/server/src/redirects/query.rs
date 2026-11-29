//! Query parameters shared by the list routes.

use std::collections::HashMap;

use crate::access::ApiError;
use crate::stats;

/// The `from` and `to` days of a stats range, by default the last 30 days up to today.
pub fn day_range(query: &HashMap<String, String>, now: i64) -> Result<(i64, i64), ApiError> {
    let today = stats::day_of(now);
    let day = |name: &str| {
        query
            .get(name)
            .map(|text| {
                stats::parse_day(text)
                    .ok_or_else(|| ApiError::bad_request(format!("{name} is a YYYY-MM-DD day")))
            })
            .transpose()
    };
    let to = day("to")?.unwrap_or(today);
    let from = day("from")?.unwrap_or(to - 29);
    if from > to || to - from >= 400 {
        return Err(ApiError::bad_request(
            "from is before to and at most 400 days back",
        ));
    }
    Ok((from, to))
}

/// A boolean query parameter: `true` or `false`.
pub fn flag(query: &HashMap<String, String>, name: &str) -> Result<Option<bool>, ApiError> {
    query
        .get(name)
        .map(|value| match value.as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(ApiError::bad_request(format!("{name} is true or false"))),
        })
        .transpose()
}

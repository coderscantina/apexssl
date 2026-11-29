//! Query parameters shared by the list routes.

use std::collections::HashMap;

use crate::redirects::ApiError;
use crate::stats;

/// `limit` (default 100, at most 1,000) and `cursor` of a paged list. The cursor is the offset
/// of the next page.
#[derive(Debug, Clone, Copy)]
pub struct Paging {
    pub limit: i64,
    pub offset: i64,
}

impl Paging {
    pub fn from_query(query: &HashMap<String, String>) -> Result<Self, ApiError> {
        let limit = match query.get("limit") {
            None => 100,
            Some(limit) => limit
                .parse()
                .ok()
                .filter(|limit| (1..=1000).contains(limit))
                .ok_or_else(|| ApiError::bad_request("limit is 1 to 1000"))?,
        };
        let offset = match query.get("cursor") {
            None => 0,
            Some(cursor) => cursor
                .parse()
                .ok()
                .filter(|offset: &i64| *offset >= 0)
                .ok_or_else(|| ApiError::bad_request("bad cursor"))?,
        };
        Ok(Self { limit, offset })
    }

    /// Cuts the extra row a query fetched with `limit + 1` and gives the next cursor.
    pub fn finish<T>(self, mut items: Vec<T>) -> (Vec<T>, Option<String>) {
        let limit = usize::try_from(self.limit).expect("positive");
        if items.len() > limit {
            items.truncate(limit);
            (items, Some((self.offset + self.limit).to_string()))
        } else {
            (items, None)
        }
    }
}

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

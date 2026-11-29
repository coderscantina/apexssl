//! Hit counters. Milestone 02 item 5 fills this in: in-memory counts flushed to `rule_hits`,
//! `domain_hits` and `unmatched_paths` every 5 seconds, per decision 0006.

use apexssl_engine::Redirect;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Counts one answered request. Called by the redirect listener for every redirect, never by
/// the URL tester. Does nothing yet.
pub fn record(_redirect: &Redirect<'_>) {}

const DAY_MS: i64 = 86_400_000;

/// The day (days since 1970-01-01, UTC) of a Unix time in milliseconds.
pub fn day_of(at: i64) -> i64 {
    at.div_euclid(DAY_MS)
}

/// Parses `YYYY-MM-DD` into a day.
pub fn parse_day(text: &str) -> Option<i64> {
    let mut parts = text.splitn(3, '-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let days_in_month = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=days_in_month).contains(&d) {
        return None;
    }
    // Days from civil, after Howard Hinnant's algorithm.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Hits of a domain per day from `from` to `to`, both included, days without hits as 0.
pub async fn domain_days(
    db: &SqlitePool,
    domain_id: Uuid,
    from: i64,
    to: i64,
) -> sqlx::Result<Vec<u64>> {
    let rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT day, rule_hits + default_hits FROM domain_hits \
         WHERE domain_id = ? AND day BETWEEN ? AND ?",
    )
    .bind(domain_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await?;
    let mut days = vec![0; usize::try_from(to - from + 1).unwrap_or(0)];
    for (day, hits) in rows {
        days[usize::try_from(day - from).expect("in range")] = u64::try_from(hits).unwrap_or(0);
    }
    Ok(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_days_in_utc() {
        assert_eq!(parse_day("1970-01-01"), Some(0));
        assert_eq!(parse_day("2026-11-29"), Some(day_of(1_795_910_400_000)));
        assert_eq!(parse_day("2024-02-29"), Some(19_782));
        assert_eq!(parse_day("2025-02-29"), None);
        assert_eq!(parse_day("2026-1-01"), None);
    }
}

//! Days as the storage contract keeps them: days since 1970-01-01 in UTC, written
//! `YYYY-MM-DD` on the wire.

const DAY_MS: i64 = 86_400_000;
/// Months of counters kept, per decision 0006.
const RETENTION_MONTHS: i64 = 13;

/// The day of a Unix time in milliseconds.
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
    if !(1..=12).contains(&m) || !(1..=days_in_month(y, m)).contains(&d) {
        return None;
    }
    Some(from_civil(y, m, d))
}

/// Writes a day as `YYYY-MM-DD`.
pub fn format_day(day: i64) -> String {
    let (y, m, d) = to_civil(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The first day kept on `today`: the same day of the month 13 months earlier, or that
/// month's last day when it is shorter.
pub fn retention_start(today: i64) -> i64 {
    let (y, m, d) = to_civil(today);
    let months = y * 12 + (m - 1) - RETENTION_MONTHS;
    let (y, m) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    from_civil(y, m, d.min(days_in_month(y, m)))
}

/// One value per day from `from` to `to`, both included, from `(day, value)` rows in that
/// range. Days without a row get the default.
pub fn fill<T: Default + Clone>(
    from: i64,
    to: i64,
    rows: impl IntoIterator<Item = (i64, T)>,
) -> Vec<T> {
    let mut days = vec![T::default(); usize::try_from(to - from + 1).unwrap_or(0)];
    for (day, value) in rows {
        days[usize::try_from(day - from).expect("in range")] = value;
    }
    days
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// Days from civil and back, after Howard Hinnant's algorithms.

fn from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn to_civil(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_writes_days_in_utc() {
        assert_eq!(parse_day("1970-01-01"), Some(0));
        assert_eq!(parse_day("2026-11-29"), Some(day_of(1_795_910_400_000)));
        assert_eq!(parse_day("2024-02-29"), Some(19_782));
        assert_eq!(parse_day("2025-02-29"), None);
        assert_eq!(parse_day("2026-1-01"), None);
        assert_eq!(parse_day("2026-13-01"), None);
        for text in ["1970-01-01", "2024-02-29", "2026-11-29", "2000-12-31"] {
            assert_eq!(format_day(parse_day(text).unwrap()), text);
        }
    }

    #[test]
    fn keeps_thirteen_months() {
        let start = |today| format_day(retention_start(parse_day(today).unwrap()));
        assert_eq!(start("2026-11-29"), "2025-10-29");
        assert_eq!(start("2027-03-31"), "2026-02-28");
        assert_eq!(start("2026-01-15"), "2024-12-15");
    }
}

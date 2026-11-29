//! The CSV form of a rule set (`docs/contracts/api.md#csv`).

use apexssl_engine::{DomainRecord, RuleKind};
use apexssl_protocol::{RuleInput, RuleSetDefault};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::access::ApiError;
use crate::redirects::rules::wire_kind;
use crate::redirects::store;

const COLUMNS: [&str; 7] = [
    "type",
    "source",
    "target",
    "status",
    "keep_path",
    "keep_query",
    "enabled",
];

/// A parsed CSV body. Rows with a problem are left out of `rules` and `default`.
pub struct Parsed {
    /// With its data row, counted from 0.
    pub default: Option<(usize, RuleSetDefault)>,
    pub rules: Vec<(usize, RuleInput)>,
    pub problems: Vec<ApiError>,
}

/// Parses the body. Malformed CSV, invalid UTF-8 or another header answer 400.
pub fn parse(bytes: &[u8]) -> Result<Parsed, ApiError> {
    let mut reader = ::csv::ReaderBuilder::new().from_reader(bytes);
    let malformed = |error: ::csv::Error| ApiError::bad_request(format!("malformed CSV: {error}"));
    let headers = reader.headers().map_err(malformed)?.clone();
    let has_enabled = match headers.len() {
        6 | 7 if headers.iter().zip(COLUMNS).all(|(a, b)| a == b) => headers.len() == 7,
        _ => {
            return Err(ApiError::bad_request(format!(
                "the header line is {}",
                COLUMNS.join(",")
            )));
        }
    };

    let mut parsed = Parsed {
        default: None,
        rules: Vec::new(),
        problems: Vec::new(),
    };
    for (row, record) in reader.records().enumerate() {
        let record = record.map_err(malformed)?;
        let get = |column: usize| record.get(column).unwrap_or_default().trim();
        let problem = |column: &str, message: &'static str| {
            ApiError::validation(&format!("rules[{row}].{column}"), message)
        };
        let flag = |column: usize, default: bool| match get(column) {
            "" => Ok(default),
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(problem(COLUMNS[column], "true or false")),
        };
        let status = match get(3) {
            "" => Ok(301),
            text => text
                .parse::<u16>()
                .map_err(|_| problem("status", "301, 302, 307 or 308")),
        };
        let keep_path = flag(4, false);
        let keep_query = flag(5, false);
        let enabled = if has_enabled { flag(6, true) } else { Ok(true) };
        let (status, keep_path, keep_query, enabled) =
            match (status, keep_path, keep_query, enabled) {
                (Ok(s), Ok(p), Ok(q), Ok(e)) => (s, p, q, e),
                (s, p, q, e) => {
                    parsed
                        .problems
                        .extend([s.err(), p.err(), q.err(), e.err()].into_iter().flatten());
                    continue;
                }
            };
        let source = get(1).to_owned();
        let mut target = get(2).to_owned();
        let kind = match get(0) {
            "default" => {
                if parsed.default.is_some() {
                    parsed
                        .problems
                        .push(problem("type", "at most one default row"));
                } else if !source.is_empty() {
                    parsed
                        .problems
                        .push(problem("source", "empty on the default row"));
                } else {
                    let default = RuleSetDefault {
                        target,
                        status,
                        keep_path,
                        keep_query,
                    };
                    parsed.default = Some((row, default));
                }
                continue;
            }
            "exact" => RuleKind::Exact,
            "prefix" => RuleKind::Prefix,
            "regex" => RuleKind::Regex,
            _ => {
                parsed
                    .problems
                    .push(problem("type", "default, exact, prefix or regex"));
                continue;
            }
        };
        if keep_path {
            if kind != RuleKind::Prefix {
                parsed
                    .problems
                    .push(problem("keep_path", "only prefix rules keep the path"));
                continue;
            }
            if !target.ends_with("/*") {
                target.push_str(if target.ends_with('/') { "*" } else { "/*" });
            }
        }
        parsed.rules.push((
            row,
            RuleInput {
                kind: wire_kind(kind),
                source,
                target,
                status: Some(status),
                keep_query: Some(keep_query),
                enabled: Some(enabled),
            },
        ));
    }
    Ok(parsed)
}

/// The export of the domain with this name, or None when there is none. For the CLI.
pub async fn export_named(db: &SqlitePool, name: &str) -> anyhow::Result<Option<String>> {
    let name = name.trim().to_ascii_lowercase();
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM domains WHERE name = ?")
        .bind(&name)
        .fetch_optional(db)
        .await?;
    let Some(id) = id else {
        return Ok(None);
    };
    let mut conn = db.acquire().await?;
    Ok(store::load(&mut conn, id)
        .await?
        .map(|stored| export(&stored.record)))
}

/// The domain's default and every rule, in the list order of the rules routes.
pub fn export(record: &DomainRecord) -> String {
    let mut writer = ::csv::Writer::from_writer(Vec::new());
    let bool_text = |value: bool| if value { "true" } else { "false" };
    let write = |writer: &mut ::csv::Writer<Vec<u8>>, row: [&str; 7]| {
        writer.write_record(row).expect("writing to memory");
    };
    write(&mut writer, COLUMNS);
    let status = record.default_status.to_string();
    write(
        &mut writer,
        [
            "default",
            "",
            &record.default_target,
            &status,
            bool_text(record.default_keep_path),
            bool_text(record.default_keep_query),
            "",
        ],
    );
    let mut rules: Vec<_> = record.rules.iter().collect();
    rules.sort_by(|a, b| {
        let rank = |kind| match kind {
            RuleKind::Exact => 0,
            RuleKind::Prefix => 1,
            RuleKind::Regex => 2,
        };
        (rank(a.kind), a.position, &a.source).cmp(&(rank(b.kind), b.position, &b.source))
    });
    for rule in rules {
        let status = rule.status.to_string();
        let keep_path = rule.kind == RuleKind::Prefix && rule.target.ends_with("/*");
        write(
            &mut writer,
            [
                rule.kind.as_str(),
                &rule.source,
                &rule.target,
                &status,
                bool_text(keep_path),
                bool_text(rule.keep_query),
                bool_text(rule.enabled),
            ],
        );
    }
    String::from_utf8(writer.into_inner().expect("writing to memory")).expect("UTF-8 in, UTF-8 out")
}

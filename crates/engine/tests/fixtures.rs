//! Runs every case and refusal in `fixtures/rules/*.json`, the format described
//! in `fixtures/rules/README.md`.

use std::path::{Path, PathBuf};

use apexssl_engine::{
    DomainRecord, Outcome, Request, RuleKind, RuleRecord, Snapshot, clean_domain, validate_domain,
};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Deserialize)]
struct Fixture {
    domains: Vec<Value>,
    cases: Vec<Case>,
    #[serde(default)]
    refused: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Domain {
    name: String,
    include_www: bool,
    default_target: String,
    default_status: u16,
    default_keep_path: bool,
    default_keep_query: bool,
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
struct Rule {
    kind: String,
    source: String,
    target: String,
    status: u16,
    keep_query: bool,
    position: i64,
    enabled: bool,
}

#[derive(Deserialize)]
struct Case {
    url: String,
    status: u16,
    location: Option<String>,
    note: String,
}

#[derive(Deserialize)]
struct Refusal {
    domain: String,
    change: Value,
    code: String,
    field: String,
    note: String,
}

/// Hands out distinct ids, since fixtures have none.
#[derive(Default)]
struct Ids(u128);

impl Ids {
    fn next(&mut self) -> Uuid {
        self.0 += 1;
        Uuid::from_u128(self.0)
    }
}

fn record(value: &Value, ids: &mut Ids) -> DomainRecord {
    let d: Domain = serde_json::from_value(value.clone()).expect("domain");
    DomainRecord {
        id: ids.next(),
        name: d.name,
        include_www: d.include_www,
        default_target: d.default_target,
        default_status: d.default_status,
        default_keep_path: d.default_keep_path,
        default_keep_query: d.default_keep_query,
        rules: d
            .rules
            .into_iter()
            .map(|r| RuleRecord {
                id: ids.next(),
                kind: RuleKind::from_name(&r.kind).expect("rule kind"),
                source: r.source,
                target: r.target,
                status: r.status,
                keep_query: r.keep_query,
                position: r.position,
                enabled: r.enabled,
            })
            .collect(),
    }
}

/// Splits a URL into host, path and query without touching any of them.
fn request(url: &str) -> Request<'_> {
    let (_, rest) = url.split_once("://").expect("scheme");
    let start = rest.find('/').expect("path");
    let (host, target) = rest.split_at(start);
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (target, None),
    };
    Request { host, path, query }
}

/// Runs one fixture file and returns its failures and its counts.
fn run(path: &Path) -> (Vec<String>, usize, usize) {
    let fixture: Fixture =
        serde_json::from_str(&std::fs::read_to_string(path).expect("read")).expect("parse");
    let mut ids = Ids::default();
    let mut failures = Vec::new();

    let mut records = Vec::new();
    for value in &fixture.domains {
        let mut domain = record(value, &mut ids);
        clean_domain(&mut domain);
        if let Err(errors) = validate_domain(&domain) {
            failures.push(format!(
                "domain {} does not validate: {errors:?}",
                domain.name
            ));
        }
        records.push(domain);
    }
    let (snapshot, skipped) = Snapshot::build(&records);
    failures.extend(skipped.iter().map(|error| format!("not built: {error}")));

    for case in &fixture.cases {
        let got = match snapshot.resolve(&request(&case.url)) {
            Outcome::Redirect(r) => (r.status, Some(r.location)),
            Outcome::UnknownHost => (444, None),
        };
        if got != (case.status, case.location.clone()) {
            failures.push(format!(
                "{}\n  expected {} {:?}\n  got      {} {:?}\n  ({})",
                case.url, case.status, case.location, got.0, got.1, case.note
            ));
        }
    }

    for refusal in &fixture.refused {
        let mut value = fixture
            .domains
            .iter()
            .find(|d| d["name"] == refusal.domain.as_str())
            .expect("refused domain")
            .clone();
        for (key, change) in refusal.change.as_object().expect("change") {
            if key == "rules" {
                let rules = value["rules"].as_array_mut().expect("rules");
                rules.extend(change.as_array().expect("rules").iter().cloned());
            } else {
                value[key] = change.clone();
            }
        }
        let mut domain = record(&value, &mut ids);
        clean_domain(&mut domain);
        let errors = validate_domain(&domain).err().unwrap_or_default();
        let found = errors
            .iter()
            .any(|e| e.code.as_str() == refusal.code && e.field == refusal.field);
        if !found {
            failures.push(format!(
                "refusal on {}: expected {} on {}, got {errors:?}\n  ({})",
                refusal.domain, refusal.code, refusal.field, refusal.note
            ));
        }
    }
    (failures, fixture.cases.len(), fixture.refused.len())
}

#[test]
fn every_rule_fixture_passes() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rules");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("fixtures/rules")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures in {}", dir.display());

    let mut failures = Vec::new();
    for file in &files {
        let (file_failures, cases, refused) = run(file);
        let name = file.file_name().expect("name").to_string_lossy();
        println!(
            "{name}: {cases} cases, {refused} refusals, {} failed",
            file_failures.len()
        );
        failures.extend(file_failures.into_iter().map(|f| format!("{name}: {f}")));
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

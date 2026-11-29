//! The redirect engine. It implements the redirect rules contract in
//! `docs/contracts/redirect-rules.md`: how a request becomes a `Location`.
//!
//! Build a [`Snapshot`] from the domain records, answer requests with
//! [`Snapshot::resolve`], and rebuild one domain with
//! [`Snapshot::with_domain`] after a write. Before a write, run
//! [`clean_domain`] and [`validate_domain`].

mod domain;
mod path;
mod pattern;
mod validate;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use uuid::Uuid;

use crate::domain::Domain;
use crate::path::{fold, normalize_path, strip_port};

pub use crate::validate::{
    MAX_REGEX_LEN, MAX_URL_LEN, ValidationCode, ValidationError, clean_domain, validate_domain,
};

/// A row of `domains` with its rows of `rules`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainRecord {
    pub id: Uuid,
    /// Lowercased, IDN as punycode.
    pub name: String,
    pub include_www: bool,
    pub default_target: String,
    pub default_status: u16,
    pub default_keep_path: bool,
    pub default_keep_query: bool,
    pub rules: Vec<RuleRecord>,
}

/// A row of `rules`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRecord {
    pub id: Uuid,
    pub kind: RuleKind,
    /// As entered. The engine normalizes it.
    pub source: String,
    pub target: String,
    pub status: u16,
    pub keep_query: bool,
    /// Order among the regex rules of a domain.
    pub position: i64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleKind {
    Exact,
    Prefix,
    Regex,
}

impl RuleKind {
    /// The name in the `kind` column and on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            RuleKind::Exact => "exact",
            RuleKind::Prefix => "prefix",
            RuleKind::Regex => "regex",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "exact" => Some(RuleKind::Exact),
            "prefix" => Some(RuleKind::Prefix),
            "regex" => Some(RuleKind::Regex),
            _ => None,
        }
    }
}

/// A request as received: the `Host` header and the request target split at
/// the first `?`. Nothing is decoded or lowercased.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub host: &'a str,
    pub path: &'a str,
    pub query: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<'a> {
    Redirect(Redirect<'a>),
    /// No domain record for the host: close the connection without a response.
    UnknownHost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect<'a> {
    pub status: u16,
    pub location: String,
    pub domain_id: Uuid,
    pub matched: Matched,
    /// The path rules were matched against, for unmatched-path counters and the
    /// URL tester. Borrowed from the request when it was already normal.
    pub normalized_path: Cow<'a, str>,
}

/// What answered: the rule to count a hit on, or the domain's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Matched {
    Rule { id: Uuid, kind: RuleKind },
    Default,
}

/// Every domain compiled for matching, by host. Cloning copies the host table
/// and shares the compiled domains.
#[derive(Clone, Default)]
pub struct Snapshot {
    hosts: HashMap<Arc<str>, Arc<Domain>>,
}

impl Snapshot {
    /// Builds every domain that compiles and returns why the others were left out, so one
    /// broken record cannot stop the service. Records that passed [`validate_domain`] all
    /// compile.
    pub fn build(domains: &[DomainRecord]) -> (Self, Vec<BuildError>) {
        let mut snapshot = Self::default();
        let skipped = domains
            .iter()
            .filter_map(|record| snapshot.add(record).err())
            .collect();
        (snapshot, skipped)
    }

    /// Adds a domain that is not in the snapshot yet, or leaves the snapshot as it was.
    pub fn add(&mut self, record: &DomainRecord) -> Result<(), BuildError> {
        let domain = Domain::compile(record)?;
        self.insert(record, domain)
    }

    /// A copy with this domain added or replaced, matched by `id`. Only this
    /// domain is compiled.
    pub fn with_domain(&self, record: &DomainRecord) -> Result<Self, BuildError> {
        let domain = Domain::compile(record)?;
        let mut snapshot = self.without_domain(record.id);
        snapshot.insert(record, domain)?;
        Ok(snapshot)
    }

    /// A copy without the domain with this `id`.
    pub fn without_domain(&self, id: Uuid) -> Self {
        let hosts = self
            .hosts
            .iter()
            .filter(|(_, domain)| domain.id != id)
            .map(|(host, domain)| (Arc::clone(host), Arc::clone(domain)))
            .collect();
        Self { hosts }
    }

    pub fn resolve<'a>(&self, request: &Request<'a>) -> Outcome<'a> {
        let host = fold(strip_port(request.host));
        let Some(domain) = self.hosts.get(&*host) else {
            return Outcome::UnknownHost;
        };
        let normalized_path = normalize_path(request.path);
        let (matched, status, location) =
            domain.answer(&normalized_path, request.path, request.query);
        Outcome::Redirect(Redirect {
            status,
            location,
            domain_id: domain.id,
            matched,
            normalized_path,
        })
    }

    /// Adds the domain under its name and `www`, or under neither when one is taken.
    fn insert(&mut self, record: &DomainRecord, domain: Domain) -> Result<(), BuildError> {
        let domain = Arc::new(domain);
        let www = record.include_www.then(|| format!("www.{}", record.name));
        let hosts = || std::iter::once(record.name.as_str()).chain(www.as_deref());
        if let Some(host) = hosts().find(|host| self.hosts.contains_key(*host)) {
            return Err(BuildError::DuplicateHost {
                host: host.to_owned(),
            });
        }
        for host in hosts() {
            self.hosts.insert(host.into(), Arc::clone(&domain));
        }
        Ok(())
    }
}

/// Why a domain could not be built. Records that passed [`validate_domain`]
/// and the storage constraints do not cause any of these.
#[derive(Debug)]
pub enum BuildError {
    /// A regex rule, or the set of a domain's regex rules, did not compile.
    Regex {
        domain: Uuid,
        error: Box<dyn std::error::Error + Send + Sync>,
    },
    /// Two enabled rules of one kind have the same normalized source.
    DuplicateSource { domain: Uuid, rule: Uuid },
    /// Two domain records answer for the same host, directly or through `www`.
    DuplicateHost { host: String },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Regex { domain, error } => {
                write!(f, "domain {domain}: regex rules do not compile: {error}")?;
                // `regex-automata` names the cause, such as the size limit, in its sources.
                let mut cause = error.source();
                while let Some(error) = cause {
                    write!(f, ": {error}")?;
                    cause = error.source();
                }
                Ok(())
            }
            BuildError::DuplicateSource { domain, rule } => {
                write!(
                    f,
                    "domain {domain}: rule {rule} repeats a normalized source"
                )
            }
            BuildError::DuplicateHost { host } => {
                write!(f, "two domain records answer for {host}")
            }
        }
    }
}

/// The message includes the regex error's causes, so there is no source.
impl std::error::Error for BuildError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(id: u128, name: &str, rules: Vec<RuleRecord>) -> DomainRecord {
        DomainRecord {
            id: Uuid::from_u128(id),
            name: name.into(),
            include_www: true,
            default_target: "https://target.example/".into(),
            default_status: 301,
            default_keep_path: false,
            default_keep_query: false,
            rules,
        }
    }

    fn exact(id: u128, source: &str, target: &str) -> RuleRecord {
        RuleRecord {
            id: Uuid::from_u128(id),
            kind: RuleKind::Exact,
            source: source.into(),
            target: target.into(),
            status: 302,
            keep_query: false,
            position: 0,
            enabled: true,
        }
    }

    fn build(domains: &[DomainRecord]) -> Snapshot {
        let (snapshot, skipped) = Snapshot::build(domains);
        assert!(skipped.is_empty(), "{skipped:?}");
        snapshot
    }

    fn regex(id: u128, source: &str, target: &str, position: i64) -> RuleRecord {
        RuleRecord {
            kind: RuleKind::Regex,
            position,
            ..exact(id, source, target)
        }
    }

    /// A domain whose regex rules each compile but are too large together.
    fn too_large(id: u128, name: &str) -> DomainRecord {
        let rules = (0..20)
            .map(|i| {
                regex(
                    100 + i,
                    &format!(r"/r{i}/\w{{30}}"),
                    "https://t.example/",
                    i as i64 + 1,
                )
            })
            .collect();
        domain(id, name, rules)
    }

    fn resolve<'a>(snapshot: &Snapshot, host: &'a str, path: &'a str) -> Outcome<'a> {
        snapshot.resolve(&Request {
            host,
            path,
            query: None,
        })
    }

    #[test]
    fn reports_the_matched_rule_and_the_normalized_path() {
        let a = domain(
            1,
            "a.example",
            vec![exact(10, "/old", "https://t.example/new")],
        );
        let snapshot = build(&[a]);
        let Outcome::Redirect(hit) = resolve(&snapshot, "a.example", "/OLD/") else {
            panic!("known host");
        };
        assert_eq!(hit.domain_id, Uuid::from_u128(1));
        let rule = Uuid::from_u128(10);
        assert_eq!(
            hit.matched,
            Matched::Rule {
                id: rule,
                kind: RuleKind::Exact
            }
        );
        assert_eq!(hit.normalized_path, "/OLD");
        let Outcome::Redirect(miss) = resolve(&snapshot, "a.example", "/x") else {
            panic!("known host");
        };
        assert_eq!(miss.matched, Matched::Default);
    }

    #[test]
    fn regex_rules_answer_in_position_order_with_their_captures() {
        // More rules than the PikeVM-only set takes, so the lazy DFA finds them.
        let mut rules: Vec<RuleRecord> = (0..12)
            .map(|i| {
                regex(
                    100 + i,
                    &format!("/x{i}"),
                    "https://t.example/x",
                    i as i64 + 10,
                )
            })
            .collect();
        rules.push(regex(1, "/a/(.*)", "https://t.example/late/$1", 30));
        rules.push(regex(2, r"/a/(?<n>\d+)", "https://t.example/n/${n}", 20));
        let snapshot = build(&[domain(1, "a.example", rules)]);
        let location = |path| match resolve(&snapshot, "a.example", path) {
            Outcome::Redirect(r) => r.location,
            Outcome::UnknownHost => panic!("known host"),
        };
        assert_eq!(location("/a/42"), "https://t.example/n/42");
        assert_eq!(location("/a/b c"), "https://t.example/late/b%20c");
        assert_eq!(location("/x11"), "https://t.example/x");
    }

    #[test]
    fn refuses_regex_rules_too_large_together_on_the_rule_that_crosses_the_limit() {
        let record = too_large(1, "a.example");
        let errors = validate_domain(&record).unwrap_err();
        let [error] = &errors[..] else {
            panic!("{errors:?}");
        };
        assert_eq!(error.code, ValidationCode::RegexSetTooLarge);
        let tipping: usize = error.field["rules[".len()..]
            .strip_suffix("].source")
            .and_then(|i| i.parse().ok())
            .expect("a rule's source");
        let first = |n| DomainRecord {
            rules: record.rules[..n].to_vec(),
            ..record.clone()
        };
        assert!(validate_domain(&first(tipping)).is_ok());
        assert!(validate_domain(&first(tipping + 1)).is_err());
    }

    #[test]
    fn build_leaves_out_a_domain_that_does_not_compile() {
        let good = domain(
            1,
            "a.example",
            vec![exact(10, "/old", "https://t.example/a")],
        );
        let (snapshot, skipped) = Snapshot::build(&[too_large(2, "b.example"), good]);
        assert!(matches!(
            skipped[..],
            [BuildError::Regex { domain, .. }] if domain == Uuid::from_u128(2)
        ));
        assert!(matches!(
            resolve(&snapshot, "b.example", "/"),
            Outcome::UnknownHost
        ));
        assert!(matches!(
            resolve(&snapshot, "a.example", "/old"),
            Outcome::Redirect(_)
        ));
    }

    #[test]
    fn rebuilds_one_domain_and_keeps_the_others() {
        let a = domain(
            1,
            "a.example",
            vec![exact(10, "/old", "https://t.example/a")],
        );
        let b = domain(2, "b.example", vec![]);
        let snapshot = build(&[a.clone(), b.clone()]);

        let mut a2 = a.clone();
        a2.include_www = false;
        a2.rules[0].target = "https://t.example/a2".into();
        let next = snapshot.with_domain(&a2).unwrap();
        let location = |s: &Snapshot, host| match resolve(s, host, "/old") {
            Outcome::Redirect(r) => Some(r.location),
            Outcome::UnknownHost => None,
        };
        assert_eq!(
            location(&next, "a.example").as_deref(),
            Some("https://t.example/a2")
        );
        assert_eq!(location(&next, "www.a.example"), None);
        assert_eq!(
            location(&snapshot, "www.a.example").as_deref(),
            Some("https://t.example/a")
        );
        assert!(Arc::ptr_eq(
            &snapshot.hosts["b.example"],
            &next.hosts["b.example"]
        ));

        let gone = next.without_domain(a.id);
        assert_eq!(location(&gone, "a.example"), None);
        assert!(location(&gone, "b.example").is_some());

        let taken = domain(3, "www.b.example", vec![]);
        assert!(matches!(
            next.with_domain(&taken),
            Err(BuildError::DuplicateHost { .. })
        ));
    }
}

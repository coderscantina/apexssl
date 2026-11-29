//! DNS checks against public resolvers: what to ask, and what the answers mean for a domain.
//!
//! [`Dns`] asks every configured resolver at once and is injectable, so lifecycle tests run
//! without the network. [`evaluate`] turns the answers into the expected records table of the
//! lifecycle contract and a verdict, and is also used to show the last check's records.

mod public;

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;

use apexssl_protocol::{DnsRecord, DnsRecordStatus, DnsRecordType};

pub use public::PublicDns;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// One answer per resolver, in the configured order. None when that lookup failed (a timeout
/// or a server error). A name or type without records is an empty list.
pub type Answers = Vec<Option<Vec<String>>>;

/// Asks every configured resolver for the records of one name and type.
pub trait Dns: Send + Sync {
    /// Values are lowercased addresses, names without the trailing dot, and TXT strings.
    fn lookup<'a>(&'a self, name: &'a str, kind: DnsRecordType) -> BoxFuture<'a, Answers>;
}

/// Answers per `"<name> <type>"`, as stored in `domain_checks.dns_records`.
pub type Lookups = BTreeMap<String, Answers>;

/// What the instance expects for one domain record.
#[derive(Debug, Clone, Copy)]
pub struct Expected<'a> {
    pub name: &'a str,
    pub include_www: bool,
    pub ipv4: Option<&'a str>,
    pub ipv6: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Every record is as expected and the resolvers agree.
    Pass,
    /// Records are missing, none is wrong: DNS does not point here yet.
    Pending,
    /// DNS answers with other addresses or extra records.
    Misconfigured,
    /// The resolvers disagree or failed, or the instance has no public IPv4 yet.
    Inconclusive,
}

pub struct Evaluation {
    pub records: Vec<DnsRecord>,
    pub verdict: Verdict,
}

fn key(name: &str, kind: DnsRecordType) -> String {
    let kind = match kind {
        DnsRecordType::A => "A",
        DnsRecordType::Aaaa => "AAAA",
        DnsRecordType::Cname => "CNAME",
        DnsRecordType::Txt => "TXT",
    };
    format!("{name} {kind}")
}

/// Asks the resolvers for everything [`evaluate`] needs, all lookups at once.
pub async fn lookup_domain(dns: &dyn Dns, name: &str, include_www: bool) -> Lookups {
    let www = format!("www.{name}");
    let mut queries = vec![(name, DnsRecordType::A), (name, DnsRecordType::Aaaa)];
    if include_www {
        queries.extend([
            (www.as_str(), DnsRecordType::Cname),
            (www.as_str(), DnsRecordType::A),
            (www.as_str(), DnsRecordType::Aaaa),
        ]);
    }
    let answers =
        futures_util::future::join_all(queries.iter().map(|&(name, kind)| dns.lookup(name, kind)))
            .await;
    queries
        .iter()
        .zip(answers)
        .map(|(&(name, kind), answers)| (key(name, kind), answers))
        .collect()
}

/// The expected records with what `lookups` found, and whether the domain passes.
pub fn evaluate(expected: &Expected<'_>, lookups: &Lookups) -> Evaluation {
    let name = expected.name;
    let addresses = |host: &str| {
        let v4: Vec<String> = expected.ipv4.iter().map(|ip| ip.to_string()).collect();
        let v6: Vec<String> = expected.ipv6.iter().map(|ip| ip.to_string()).collect();
        [
            record(host, DnsRecordType::A, v4, lookups),
            record(host, DnsRecordType::Aaaa, v6, lookups),
        ]
    };
    let mut records = addresses(name).to_vec();
    if expected.include_www {
        let www = format!("www.{name}");
        let cname = record(&www, DnsRecordType::Cname, vec![name.to_owned()], lookups);
        let www_addresses = addresses(&www);
        // A www with addresses and no CNAME is checked like the apex; otherwise the CNAME is
        // the record to set.
        let by_address =
            cname.found.is_empty() && www_addresses.iter().any(|record| !record.found.is_empty());
        if by_address {
            records.extend(www_addresses);
        } else {
            records.push(cname);
        }
    }

    let verdict = if expected.ipv4.is_none() || records.iter().any(|r| !r.resolvers_agree) {
        Verdict::Inconclusive
    } else if records.iter().all(|r| r.status == DnsRecordStatus::Ok) {
        Verdict::Pass
    } else if records
        .iter()
        .all(|r| matches!(r.status, DnsRecordStatus::Ok | DnsRecordStatus::Missing))
    {
        Verdict::Pending
    } else {
        Verdict::Misconfigured
    };
    Evaluation { records, verdict }
}

/// The TXT record that proves control for a transfer, with what `answers` found. `ok` means
/// every resolver sees it.
pub fn transfer_record(domain: &str, token: &str, answers: Option<&Answers>) -> DnsRecord {
    let name = format!("_apexssl.{domain}");
    let value = format!("apexssl-verify={token}");
    let (found, agree) = merge(answers);
    let everywhere = answers.is_some_and(|answers| {
        !answers.is_empty()
            && answers
                .iter()
                .all(|a| a.as_ref().is_some_and(|a| a.contains(&value)))
    });
    let status = if everywhere {
        DnsRecordStatus::Ok
    } else if found.is_empty() {
        DnsRecordStatus::Missing
    } else {
        DnsRecordStatus::Wrong
    };
    DnsRecord {
        name,
        kind: DnsRecordType::Txt,
        expected: vec![value],
        found,
        status,
        resolvers_agree: agree,
    }
}

fn record(name: &str, kind: DnsRecordType, expected: Vec<String>, lookups: &Lookups) -> DnsRecord {
    let (found, resolvers_agree) = merge(lookups.get(&key(name, kind)));
    let same = |a: &[String], b: &[String]| canonical(a) == canonical(b);
    let status = if same(&found, &expected) {
        DnsRecordStatus::Ok
    } else if found.is_empty() {
        DnsRecordStatus::Missing
    } else if expected.is_empty() {
        DnsRecordStatus::Unexpected
    } else {
        DnsRecordStatus::Wrong
    };
    DnsRecord {
        name: name.to_owned(),
        kind,
        expected,
        found,
        status,
        resolvers_agree,
    }
}

/// Everything any resolver found, sorted, and whether all resolvers answered the same.
fn merge(answers: Option<&Answers>) -> (Vec<String>, bool) {
    let Some(answers) = answers.filter(|a| !a.is_empty()) else {
        return (Vec::new(), false);
    };
    let sets: Vec<Option<BTreeSet<String>>> = answers
        .iter()
        .map(|answer| answer.as_deref().map(canonical))
        .collect();
    let agree = sets.iter().all(|set| set.is_some() && *set == sets[0]);
    let found = sets
        .into_iter()
        .flatten()
        .flatten()
        .collect::<BTreeSet<_>>();
    (found.into_iter().collect(), agree)
}

/// Values compared as sets, addresses in their canonical form.
fn canonical(values: &[String]) -> BTreeSet<String> {
    values
        .iter()
        .map(|value| match value.parse::<IpAddr>() {
            Ok(ip) => ip.to_string(),
            Err(_) => value.trim_end_matches('.').to_ascii_lowercase(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookups(entries: &[(&str, &[&[&str]])]) -> Lookups {
        entries
            .iter()
            .map(|(key, answers)| {
                let answers = answers
                    .iter()
                    .map(|values| Some(values.iter().map(|v| v.to_string()).collect()))
                    .collect();
                (key.to_string(), answers)
            })
            .collect()
    }

    const EXPECTED: Expected<'static> = Expected {
        name: "example.com",
        include_www: true,
        ipv4: Some("203.0.113.7"),
        ipv6: None,
    };

    #[test]
    fn passes_with_the_apex_address_and_a_www_cname() {
        let found = lookups(&[
            ("example.com A", &[&["203.0.113.7"], &["203.0.113.7"]]),
            ("example.com AAAA", &[&[], &[]]),
            (
                "www.example.com CNAME",
                &[&["example.com"], &["example.com"]],
            ),
        ]);
        let evaluation = evaluate(&EXPECTED, &found);
        assert_eq!(evaluation.verdict, Verdict::Pass);
        let kinds: Vec<_> = evaluation
            .records
            .iter()
            .map(|r| (r.name.as_str(), r.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                ("example.com", DnsRecordType::A),
                ("example.com", DnsRecordType::Aaaa),
                ("www.example.com", DnsRecordType::Cname),
            ]
        );
    }

    #[test]
    fn tells_missing_records_from_wrong_ones_and_disagreeing_resolvers() {
        let nothing = lookups(&[
            ("example.com A", &[&[], &[]]),
            ("example.com AAAA", &[&[], &[]]),
            ("www.example.com CNAME", &[&[], &[]]),
        ]);
        assert_eq!(evaluate(&EXPECTED, &nothing).verdict, Verdict::Pending);

        let other = lookups(&[
            ("example.com A", &[&["198.51.100.1"], &["198.51.100.1"]]),
            ("example.com AAAA", &[&["2001:db8::1"], &["2001:db8::1"]]),
            (
                "www.example.com CNAME",
                &[&["example.com"], &["example.com"]],
            ),
        ]);
        let evaluation = evaluate(&EXPECTED, &other);
        assert_eq!(evaluation.verdict, Verdict::Misconfigured);
        assert_eq!(evaluation.records[0].status, DnsRecordStatus::Wrong);
        assert_eq!(evaluation.records[1].status, DnsRecordStatus::Unexpected);

        let split = lookups(&[
            ("example.com A", &[&["203.0.113.7"], &["198.51.100.1"]]),
            ("example.com AAAA", &[&[], &[]]),
            (
                "www.example.com CNAME",
                &[&["example.com"], &["example.com"]],
            ),
        ]);
        let evaluation = evaluate(&EXPECTED, &split);
        assert_eq!(evaluation.verdict, Verdict::Inconclusive);
        assert!(!evaluation.records[0].resolvers_agree);
    }
}

//! Save-time cleanup and validation of a domain record and its rules.

use std::collections::HashSet;
use std::fmt;

use crate::domain::Domain;
use crate::path::{
    Url, clean_target, exact_key, has_query, next_capture, normalize_path, prefix_key,
};
use crate::pattern::{self, Pattern, Set};
use crate::{DomainRecord, RuleKind, RuleRecord};

/// The longest `source`, `target` and `default_target` in bytes.
pub const MAX_URL_LEN: usize = 2048;
/// The longest regex `source` in bytes. It bounds the work of compiling a
/// pattern; a size limit bounds the compiled program.
pub const MAX_REGEX_LEN: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// The field at fault: `default_target`, `rules[3].source` and so on.
    pub field: String,
    pub code: ValidationCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationCode {
    /// Another rule of the same kind has the same normalized source.
    RuleExists,
    /// An exact rule or the default redirects to its own domain and path.
    SelfRedirect,
    /// A regex target uses a capture in its scheme or host.
    CaptureInHost,
    /// `default_keep_path` with a query in `default_target`.
    KeepPathWithQuery,
    InvalidRegex,
    /// The enabled regex rules of the domain compile too large together. Named on the rule,
    /// in `position` order, that crosses the limit.
    RegexSetTooLarge,
    TooLong,
    /// Not 301, 302, 307 or 308.
    BadStatus,
    /// Not an absolute `http` or `https` URL.
    BadTarget,
    /// An exact source that is no path, or a prefix source not ending in `/*`.
    BadSource,
}

impl ValidationCode {
    /// A stable name, for tests and logs.
    pub fn as_str(self) -> &'static str {
        match self {
            ValidationCode::RuleExists => "rule_exists",
            ValidationCode::SelfRedirect => "self_redirect",
            ValidationCode::CaptureInHost => "capture_in_host",
            ValidationCode::KeepPathWithQuery => "keep_path_with_query",
            ValidationCode::InvalidRegex => "invalid_regex",
            ValidationCode::RegexSetTooLarge => "regex_set_too_large",
            ValidationCode::TooLong => "too_long",
            ValidationCode::BadStatus => "bad_status",
            ValidationCode::BadTarget => "bad_target",
            ValidationCode::BadSource => "bad_source",
        }
    }

    /// The API error code: `rule_exists` (409) or `validation` (422).
    pub fn api_code(self) -> &'static str {
        match self {
            ValidationCode::RuleExists => "rule_exists",
            _ => "validation",
        }
    }
}

impl fmt::Display for ValidationCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ValidationCode::RuleExists => "another rule of this kind has the same source",
            ValidationCode::SelfRedirect => "the target redirects to this domain and path itself",
            ValidationCode::CaptureInHost => "captures may only appear after the target's host",
            ValidationCode::KeepPathWithQuery => "keep path needs a default target without a query",
            ValidationCode::InvalidRegex => "the pattern does not compile",
            ValidationCode::RegexSetTooLarge => {
                "with this rule, the domain's regex rules are too large to compile together"
            }
            ValidationCode::TooLong => "the value is too long",
            ValidationCode::BadStatus => "the status must be 301, 302, 307 or 308",
            ValidationCode::BadTarget => "the target must be an absolute http or https URL",
            ValidationCode::BadSource => {
                "an exact source starts with /, a prefix source also ends in /*"
            }
        })
    }
}

/// The save-time cleanup: targets that end in a bare `?` lose it.
pub fn clean_domain(domain: &mut DomainRecord) {
    let targets = std::iter::once(&mut domain.default_target)
        .chain(domain.rules.iter_mut().map(|rule| &mut rule.target));
    for target in targets {
        let len = clean_target(target).len();
        target.truncate(len);
    }
}

/// Checks a domain record and all its rules before they are written. A bare
/// `?` counts as no query, so this gives the same answer before and after
/// [`clean_domain`].
pub fn validate_domain(domain: &DomainRecord) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();
    let mut fail = |field: String, code| errors.push(ValidationError { field, code });

    if !valid_status(domain.default_status) {
        fail("default_status".into(), ValidationCode::BadStatus);
    }
    if let Err(code) = check_target(&domain.default_target, false) {
        fail("default_target".into(), code);
    }
    if domain.default_keep_path && has_query(&domain.default_target) {
        fail(
            "default_keep_path".into(),
            ValidationCode::KeepPathWithQuery,
        );
    }

    let mut keys = HashSet::new();
    for (i, rule) in domain.rules.iter().enumerate() {
        let field = |name: &str| format!("rules[{i}].{name}");
        if !valid_status(rule.status) {
            fail(field("status"), ValidationCode::BadStatus);
        }
        let key = match source_key(rule) {
            Ok(key) => Some(key),
            Err(code) => {
                fail(field("source"), code);
                None
            }
        };
        if let Some(key) = &key
            && !keys.insert((rule.kind, key.clone()))
        {
            fail(field("source"), ValidationCode::RuleExists);
        }
        match check_target(&rule.target, rule.kind == RuleKind::Regex) {
            Err(code) => fail(field("target"), code),
            Ok(()) => {
                let loops = rule.kind == RuleKind::Exact
                    && key.as_ref().is_some_and(|key| {
                        own_path(domain, &rule.target).is_some_and(|p| exact_key(p) == *key)
                    });
                if loops {
                    fail(field("target"), ValidationCode::SelfRedirect);
                }
            }
        }
    }

    if let Some((i, code)) = regex_set_error(domain) {
        fail(format!("rules[{i}].source"), code);
    }

    if errors.is_empty() && default_loops(domain) {
        errors.push(ValidationError {
            field: "default_target".into(),
            code: ValidationCode::SelfRedirect,
        });
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn valid_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 307 | 308)
}

/// The key duplicates are compared by: the normalized, case-folded path for
/// exact and prefix sources, the pattern itself for regex sources.
fn source_key(rule: &RuleRecord) -> Result<String, ValidationCode> {
    let source = &rule.source;
    let limit = match rule.kind {
        RuleKind::Regex => MAX_REGEX_LEN,
        _ => MAX_URL_LEN,
    };
    if source.len() > limit {
        return Err(ValidationCode::TooLong);
    }
    match rule.kind {
        RuleKind::Exact if source.starts_with('/') => Ok(exact_key(source)),
        RuleKind::Prefix if source.starts_with('/') && source.ends_with("/*") => {
            Ok(prefix_key(source))
        }
        RuleKind::Exact | RuleKind::Prefix => Err(ValidationCode::BadSource),
        RuleKind::Regex if pattern::parses(source) => Ok(source.clone()),
        RuleKind::Regex => Err(ValidationCode::InvalidRegex),
    }
}

/// Compiles the enabled regex rules as the engine does and names the first rule that does
/// not compile, alone or together with the rules before it. Sources that do not parse are
/// refused on their own.
fn regex_set_error(domain: &DomainRecord) -> Option<(usize, ValidationCode)> {
    let mut regex: Vec<(usize, &RuleRecord)> = domain
        .rules
        .iter()
        .enumerate()
        .filter(|(_, r)| r.enabled && r.kind == RuleKind::Regex)
        .collect();
    if regex.iter().any(|(_, r)| !pattern::parses(&r.source)) {
        return None;
    }
    regex.sort_by_key(|(_, r)| r.position);
    if let Some((i, _)) = regex
        .iter()
        .find(|(_, r)| Pattern::compile(&r.source).is_err())
    {
        return Some((*i, ValidationCode::InvalidRegex));
    }
    let fails = |n: usize| Set::compile(regex[..n].iter().map(|(_, r)| r.source.as_str())).is_err();
    if regex.is_empty() || !fails(regex.len()) {
        return None;
    }
    // Adding a pattern never makes a set smaller, so the shortest failing run of rules ends
    // with the one that crosses the limit.
    let (mut ok, mut failing) = (0, regex.len());
    while failing - ok > 1 {
        let mid = ok + (failing - ok) / 2;
        if fails(mid) {
            failing = mid;
        } else {
            ok = mid;
        }
    }
    Some((regex[failing - 1].0, ValidationCode::RegexSetTooLarge))
}

fn check_target(target: &str, captures: bool) -> Result<(), ValidationCode> {
    if target.len() > MAX_URL_LEN {
        return Err(ValidationCode::TooLong);
    }
    let url = Url::split(target).ok_or(ValidationCode::BadTarget)?;
    if captures && next_capture(target).is_some_and(|(start, ..)| start < url.authority_end()) {
        return Err(ValidationCode::CaptureInHost);
    }
    let http = url.scheme.eq_ignore_ascii_case("http") || url.scheme.eq_ignore_ascii_case("https");
    let printable = target
        .bytes()
        .all(|b| b.is_ascii_graphic() || !b.is_ascii());
    if !http || url.host().is_empty() || !printable {
        return Err(ValidationCode::BadTarget);
    }
    Ok(())
}

/// The target's path when the target points at this domain record.
fn own_path<'a>(domain: &DomainRecord, target: &'a str) -> Option<&'a str> {
    let url = Url::split(target)?;
    let host = url.host();
    let own = *host == *domain.name
        || (domain.include_www && host.strip_prefix("www.") == Some(domain.name.as_str()));
    own.then(|| url.path())
}

/// Whether the default answers some path with a redirect to that same path.
fn default_loops(domain: &DomainRecord) -> bool {
    let Some(path) = own_path(domain, &domain.default_target) else {
        return false;
    };
    let path = normalize_path(path);
    if domain.default_keep_path {
        // The target's path comes before every request path, so only an empty
        // one gives the request path back.
        return path == "/";
    }
    Domain::compile(domain).is_ok_and(|d| d.answers_with_default(&path))
}

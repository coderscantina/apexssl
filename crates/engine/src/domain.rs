//! One domain record compiled for matching.

use std::collections::HashMap;

use regex::{Captures, Regex, RegexSet};
use uuid::Uuid;

use crate::path::{GroupRef, exact_key, fold, next_capture, prefix_key, push_encoded};
use crate::{BuildError, DomainRecord, Matched, RuleKind};

pub(crate) struct Domain {
    pub id: Uuid,
    exact: HashMap<Box<str>, Answer>,
    /// Keyed by the normalized, case-folded prefix without `/*`, `/` for `/*`.
    prefix: HashMap<Box<str>, PrefixAnswer>,
    regex: Option<RegexRules>,
    default: DefaultAnswer,
}

struct Answer {
    id: Uuid,
    status: u16,
    keep_query: bool,
    target: Box<str>,
}

struct PrefixAnswer {
    /// The target without its `*` when `append` is set.
    answer: Answer,
    append: bool,
}

struct RegexRules {
    set: RegexSet,
    /// In `position` order, index for index with the set's patterns.
    rules: Vec<RegexRule>,
}

struct RegexRule {
    id: Uuid,
    status: u16,
    keep_query: bool,
    regex: Regex,
    target: Vec<Part>,
}

enum Part {
    Text(Box<str>),
    Group(usize),
}

impl Part {
    fn text_len(&self) -> usize {
        match self {
            Part::Text(text) => text.len(),
            Part::Group(_) => 0,
        }
    }
}

struct DefaultAnswer {
    status: u16,
    keep_path: bool,
    keep_query: bool,
    /// Without its trailing slash when `keep_path` is set.
    target: Box<str>,
}

enum Hit<'d, 'p> {
    Exact(&'d Answer),
    Prefix(&'d PrefixAnswer, &'p str),
    Regex(&'d RegexRule, Captures<'p>),
    Default,
}

impl Domain {
    pub fn compile(record: &DomainRecord) -> Result<Self, BuildError> {
        let duplicate = |rule: Uuid| BuildError::DuplicateSource {
            domain: record.id,
            rule,
        };
        let mut exact = HashMap::new();
        let mut prefix = HashMap::new();
        let mut regex = Vec::new();
        for rule in record.rules.iter().filter(|r| r.enabled) {
            let answer = Answer {
                id: rule.id,
                status: rule.status,
                keep_query: rule.keep_query,
                target: rule.target.as_str().into(),
            };
            match rule.kind {
                RuleKind::Exact => {
                    if exact
                        .insert(exact_key(&rule.source).into(), answer)
                        .is_some()
                    {
                        return Err(duplicate(rule.id));
                    }
                }
                RuleKind::Prefix => {
                    let base = rule.target.strip_suffix('*').filter(|t| t.ends_with('/'));
                    let answer = PrefixAnswer {
                        answer: Answer {
                            target: base.map_or(answer.target, Into::into),
                            ..answer
                        },
                        append: base.is_some(),
                    };
                    if prefix
                        .insert(prefix_key(&rule.source).into(), answer)
                        .is_some()
                    {
                        return Err(duplicate(rule.id));
                    }
                }
                RuleKind::Regex => regex.push(rule),
            }
        }

        regex.sort_by_key(|r| r.position);
        let regex = if regex.is_empty() {
            None
        } else {
            let compile_error = |error| BuildError::Regex {
                domain: record.id,
                error,
            };
            let patterns: Vec<String> = regex
                .iter()
                .map(|r| format!(r"\A(?:{})\z", r.source))
                .collect();
            let set = RegexSet::new(&patterns).map_err(compile_error)?;
            let rules = regex
                .iter()
                .zip(&patterns)
                .map(|(rule, pattern)| {
                    let regex = Regex::new(pattern).map_err(compile_error)?;
                    Ok(RegexRule {
                        id: rule.id,
                        status: rule.status,
                        keep_query: rule.keep_query,
                        target: parse_target(&rule.target, &regex),
                        regex,
                    })
                })
                .collect::<Result<_, _>>()?;
            Some(RegexRules { set, rules })
        };

        let target = &record.default_target;
        let target = if record.default_keep_path {
            target.strip_suffix('/').unwrap_or(target)
        } else {
            target
        };
        Ok(Self {
            id: record.id,
            exact,
            prefix,
            regex,
            default: DefaultAnswer {
                status: record.default_status,
                keep_path: record.default_keep_path,
                keep_query: record.default_keep_query,
                target: target.into(),
            },
        })
    }

    /// Answers a normalized path. `raw_path` is the path as received, for
    /// `keep_path`.
    pub fn answer(
        &self,
        path: &str,
        raw_path: &str,
        query: Option<&str>,
    ) -> (Matched, u16, String) {
        let query = query.filter(|q| !q.is_empty());
        let extra = raw_path.len() + query.map_or(0, |q| q.len() + 1);
        let with = |target: &str| {
            let mut location = String::with_capacity(target.len() + extra);
            location.push_str(target);
            location
        };
        let rule = |id, kind| Matched::Rule { id, kind };

        let (matched, status, keep_query, mut location) = match self.find(path) {
            Hit::Exact(a) => (
                rule(a.id, RuleKind::Exact),
                a.status,
                a.keep_query,
                with(&a.target),
            ),
            Hit::Prefix(p, remainder) => {
                let a = &p.answer;
                let mut location = with(&a.target);
                if p.append {
                    push_encoded(&mut location, remainder);
                }
                (
                    rule(a.id, RuleKind::Prefix),
                    a.status,
                    a.keep_query,
                    location,
                )
            }
            Hit::Regex(r, captures) => {
                let text: usize = r.target.iter().map(Part::text_len).sum();
                let mut location = String::with_capacity(text + extra);
                for part in &r.target {
                    match part {
                        Part::Text(text) => location.push_str(text),
                        Part::Group(i) => {
                            if let Some(group) = captures.get(*i) {
                                push_encoded(&mut location, group.as_str());
                            }
                        }
                    }
                }
                (
                    rule(r.id, RuleKind::Regex),
                    r.status,
                    r.keep_query,
                    location,
                )
            }
            Hit::Default => {
                let d = &self.default;
                let mut location = with(&d.target);
                if d.keep_path {
                    location.push_str(raw_path);
                }
                (Matched::Default, d.status, d.keep_query, location)
            }
        };

        if keep_query && let Some(query) = query {
            location.push(if location.contains('?') { '&' } else { '?' });
            location.push_str(query);
        }
        (matched, status, location)
    }

    /// Whether no enabled rule answers this normalized path.
    pub fn answers_with_default(&self, path: &str) -> bool {
        matches!(self.find(path), Hit::Default)
    }

    fn find<'p>(&self, path: &'p str) -> Hit<'_, 'p> {
        let key = fold(path);
        if let Some(answer) = self.exact.get(&*key) {
            return Hit::Exact(answer);
        }
        if let Some((answer, end)) = self.longest_prefix(&key) {
            // Folding keeps byte offsets, so `end` is valid in `path` too.
            let remainder = &path[end..];
            return Hit::Prefix(answer, remainder.strip_prefix('/').unwrap_or(remainder));
        }
        if let Some(regex) = &self.regex {
            for i in regex.set.matches(path).iter() {
                let rule = &regex.rules[i];
                if let Some(captures) = rule.regex.captures(path) {
                    return Hit::Regex(rule, captures);
                }
            }
        }
        Hit::Default
    }

    /// Looks up the path and each of its parents, longest first, so the cost
    /// grows with the path's segments, not with the number of prefixes.
    fn longest_prefix(&self, key: &str) -> Option<(&PrefixAnswer, usize)> {
        if self.prefix.is_empty() {
            return None;
        }
        let mut end = key.len();
        loop {
            let candidate = if end == 0 { "/" } else { &key[..end] };
            if let Some(answer) = self.prefix.get(candidate) {
                return Some((answer, end));
            }
            if end <= 1 {
                return None;
            }
            end = key[..end].rfind('/').unwrap_or(0);
        }
    }
}

/// Splits a regex target into text and groups. A name that is no group of the
/// pattern is left out, so it inserts nothing, like a group that did not match.
fn parse_target(target: &str, regex: &Regex) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut rest = target;
    while let Some((start, end, group)) = next_capture(rest) {
        if start > 0 {
            parts.push(Part::Text(rest[..start].into()));
        }
        let index = match group {
            GroupRef::Index(i) => Some(i),
            GroupRef::Name(name) => regex.capture_names().position(|n| n == Some(name)),
        };
        parts.extend(index.map(Part::Group));
        rest = &rest[end..];
    }
    if !rest.is_empty() {
        parts.push(Part::Text(rest.into()));
    }
    parts
}

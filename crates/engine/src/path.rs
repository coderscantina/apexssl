//! Path normalization, case folding, percent-encoding and the small URL
//! splitting the engine needs for targets.

use std::borrow::Cow;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

/// What a remainder or capture keeps unencoded: the unreserved bytes and `/`.
const PATH_KEEP: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'/');

/// Normalizes a request path or a source with steps 1 to 3 of the contract:
/// percent-decoding, merging slashes and resolving dot segments, removing
/// trailing slashes. Borrows when the path is already normal.
pub fn normalize_path(raw: &str) -> Cow<'_, str> {
    if is_normal(raw) {
        return Cow::Borrowed(raw);
    }
    Cow::Owned(resolve_segments(&decode(raw)))
}

fn is_normal(path: &str) -> bool {
    if path == "/" {
        return true;
    }
    path.strip_prefix('/').is_some_and(|rest| {
        !path.contains('%')
            && rest
                .split('/')
                .all(|s| !s.is_empty() && s != "." && s != "..")
    })
}

/// Decodes every escape as UTF-8, or nothing when one escape is invalid or the
/// result is not UTF-8.
fn decode(raw: &str) -> Cow<'_, str> {
    let bytes = raw.as_bytes();
    let valid = raw.match_indices('%').all(|(i, _)| {
        bytes
            .get(i + 1..i + 3)
            .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
    });
    if !valid {
        return Cow::Borrowed(raw);
    }
    percent_decode_str(raw)
        .decode_utf8()
        .unwrap_or(Cow::Borrowed(raw))
}

fn resolve_segments(path: &str) -> String {
    let mut segments = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            segment => segments.push(segment),
        }
    }
    if segments.is_empty() {
        return "/".to_owned();
    }
    let mut out = String::with_capacity(path.len() + 1);
    for segment in segments {
        out.push('/');
        out.push_str(segment);
    }
    out
}

/// ASCII-lowercases, borrowing when there is nothing to fold.
pub fn fold(s: &str) -> Cow<'_, str> {
    if s.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(s.to_ascii_lowercase())
    } else {
        Cow::Borrowed(s)
    }
}

/// The lookup key of an exact source.
pub fn exact_key(source: &str) -> String {
    fold(&normalize_path(source)).into_owned()
}

/// The lookup key of a prefix source `/blog/*`: the normalized `/blog`, or `/`
/// for the catch-all `/*`.
pub fn prefix_key(source: &str) -> String {
    exact_key(source.strip_suffix('*').unwrap_or(source))
}

/// Appends `s` percent-encoded for a URL path.
pub fn push_encoded(out: &mut String, s: &str) {
    out.extend(utf8_percent_encode(s, PATH_KEEP));
}

/// Drops a `:port` from a host.
pub fn strip_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

/// A target split as `scheme://authority` and the rest (path, query, fragment).
pub struct Url<'a> {
    pub scheme: &'a str,
    pub authority: &'a str,
    pub rest: &'a str,
}

impl<'a> Url<'a> {
    pub fn split(target: &'a str) -> Option<Self> {
        let (scheme, after) = target.split_once("://")?;
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let (authority, rest) = after.split_at(end);
        Some(Self {
            scheme,
            authority,
            rest,
        })
    }

    /// Where the authority ends in the target, so everything before it is
    /// scheme or host.
    pub fn authority_end(&self) -> usize {
        self.scheme.len() + 3 + self.authority.len()
    }

    /// The host, lowercased, without userinfo and port.
    pub fn host(&self) -> Cow<'a, str> {
        let host = self
            .authority
            .rsplit_once('@')
            .map_or(self.authority, |(_, h)| h);
        fold(strip_port(host))
    }

    /// The path, without query and fragment.
    pub fn path(&self) -> &'a str {
        let end = self.rest.find(['?', '#']).unwrap_or(self.rest.len());
        &self.rest[..end]
    }
}

/// Whether a target holds a query. A bare trailing `?` is no query.
pub fn has_query(target: &str) -> bool {
    target.find('?').is_some_and(|i| i + 1 < target.len())
}

/// The save-time cleanup: a target that ends in a bare `?` loses it.
pub fn clean_target(target: &str) -> &str {
    match target.find('?') {
        Some(i) if i + 1 == target.len() => &target[..i],
        _ => target,
    }
}

/// A capture reference in a regex target: `$1` (one digit), `${12}` or `${name}`.
pub enum GroupRef<'a> {
    Index(usize),
    Name(&'a str),
}

/// Finds the next capture reference in `s` and returns its byte range.
pub fn next_capture(s: &str) -> Option<(usize, usize, GroupRef<'_>)> {
    let bytes = s.as_bytes();
    let mut from = 0;
    while let Some(offset) = s[from..].find('$') {
        let i = from + offset;
        match bytes.get(i + 1) {
            Some(digit @ b'0'..=b'9') => {
                return Some((i, i + 2, GroupRef::Index(usize::from(digit - b'0'))));
            }
            Some(b'{') => {
                if let Some(len) = s[i + 2..].find('}')
                    && len > 0
                {
                    let inner = &s[i + 2..i + 2 + len];
                    let index = inner.bytes().all(|b| b.is_ascii_digit());
                    let group = index
                        .then(|| inner.parse().ok())
                        .flatten()
                        .map_or(GroupRef::Name(inner), GroupRef::Index);
                    return Some((i, i + 3 + len, group));
                }
            }
            _ => {}
        }
        from = i + 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_paths_are_borrowed() {
        assert!(matches!(normalize_path("/a/b"), Cow::Borrowed("/a/b")));
        assert!(matches!(normalize_path("/"), Cow::Borrowed("/")));
        assert!(matches!(normalize_path("/a/"), Cow::Owned(_)));
    }

    #[test]
    fn non_utf8_escapes_stay_undecoded() {
        assert_eq!(normalize_path("/a%FF/b/"), "/a%FF/b");
    }
}

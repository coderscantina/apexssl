//! Domain names as the API takes them: trimmed, lowercased, IDN as punycode.

use std::net::IpAddr;

/// The stored form of `raw`, or None when it is no hostname of at least two labels.
pub fn clean(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let trimmed = trimmed.strip_suffix('.').unwrap_or(trimmed);
    if trimmed.is_empty() || trimmed.parse::<IpAddr>().is_ok() {
        return None;
    }
    let ascii = idna::domain_to_ascii(trimmed).ok()?;
    let labels: Vec<&str> = ascii.split('.').collect();
    let label_ok = |label: &&str| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    let tld_ok = labels
        .last()
        .is_some_and(|tld| !tld.bytes().all(|b| b.is_ascii_digit()));
    (ascii.len() <= 253 && labels.len() >= 2 && labels.iter().all(label_ok) && tld_ok)
        .then_some(ascii)
}

/// The host of an origin like `https://redirects.example.com`, lowercased.
pub fn origin_host(origin: &str) -> Option<String> {
    let rest = origin.split_once("://").map_or(origin, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = host.split(':').next()?;
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercases_and_punycodes_and_refuses_what_is_no_hostname() {
        assert_eq!(clean(" Example.COM. ").as_deref(), Some("example.com"));
        assert_eq!(clean("bücher.at").as_deref(), Some("xn--bcher-kva.at"));
        for bad in [
            "localhost",
            "1.2.3.4",
            "a_b.example",
            "-a.example",
            "a..example",
            "http://a.example",
        ] {
            assert_eq!(clean(bad), None, "{bad}");
        }
        assert_eq!(
            origin_host("https://Redirects.example.com:8443").as_deref(),
            Some("redirects.example.com")
        );
    }
}

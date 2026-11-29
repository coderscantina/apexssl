//! The listener for Caddy's `tls.obtain` and `tls.renew` log entries, sent as JSON lines by the
//! Caddyfile's `output net` (decision 0009). Each failed attempt to get a certificate is stored
//! as the last issuance error of its domain (`docs/contracts/domain-lifecycle.md`).

use apexssl_protocol::IssuanceReason;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use crate::state::AppState;

/// Longer lines are cut there and fail to parse, which skips them.
const MAX_LINE: u64 = 64 * 1024;
/// Characters of Caddy's message that are stored.
const MAX_MESSAGE: usize = 2000;
const ACME_ERROR: &str = "urn:ietf:params:acme:error:";

/// One failed attempt of Caddy to get a certificate.
#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    /// The name Caddy asked for, lowercased: the domain or its `www` name.
    pub name: String,
    pub reason: IssuanceReason,
    pub message: String,
}

#[derive(Deserialize)]
struct Entry {
    level: String,
    logger: String,
    identifier: Option<String>,
    error: Option<String>,
}

/// The failure in one log line. Lines of other loggers, other levels or without a name and an
/// error are not failures.
pub fn parse(line: &[u8]) -> Option<Failure> {
    let entry: Entry = serde_json::from_slice(line).ok()?;
    if entry.level != "error" || !matches!(entry.logger.as_str(), "tls.obtain" | "tls.renew") {
        return None;
    }
    let name = entry.identifier?.trim_end_matches('.').to_ascii_lowercase();
    let message = entry.error?;
    Some(Failure {
        name,
        reason: reason(&message),
        message: message.chars().take(MAX_MESSAGE).collect(),
    })
}

/// The reason behind the first ACME problem type in Caddy's message that has one, so a
/// compound problem counts by its subproblems.
pub fn reason(message: &str) -> IssuanceReason {
    message
        .split(ACME_ERROR)
        .skip(1)
        .map(|rest| {
            let kind = rest
                .split(|c: char| !c.is_ascii_alphanumeric())
                .next()
                .unwrap_or_default();
            match kind {
                "caa" => IssuanceReason::Caa,
                "rateLimited" => IssuanceReason::RateLimited,
                "dns" | "connection" | "tls" | "incorrectResponse" => {
                    IssuanceReason::ChallengeFailed
                }
                "unauthorized" => IssuanceReason::Unauthorized,
                _ => IssuanceReason::Other,
            }
        })
        .find(|reason| *reason != IssuanceReason::Other)
        .unwrap_or(IssuanceReason::Other)
}

/// Stores the failure on the domain it names, directly or as its `www` name. Returns false
/// when no domain has that name.
pub async fn record(state: &AppState, failure: &Failure) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE domain_checks SET issuance_reason = ?1, issuance_message = ?2, \
         issuance_failed_at = ?3 WHERE domain_id = (SELECT id FROM domains \
         WHERE name = ?4 OR (include_www = 1 AND 'www.' || name = ?4))",
    )
    .bind(failure.reason.as_str())
    .bind(&failure.message)
    .bind(state.now())
    .bind(&failure.name)
    .execute(&state.db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Reads Caddy's connections until `stopped`. Caddy keeps one open and reconnects after a
/// restart of either side.
pub async fn serve(listener: TcpListener, state: AppState, mut stopped: watch::Receiver<bool>) {
    loop {
        let stream = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => stream,
                Err(error) => {
                    tracing::warn!(%error, "accept on the caddy log listener");
                    continue;
                }
            },
            _ = stopped.wait_for(|stop| *stop) => return,
        };
        tokio::spawn(read(stream, state.clone(), stopped.clone()));
    }
}

async fn read(stream: TcpStream, state: AppState, mut stopped: watch::Receiver<bool>) {
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    loop {
        line.clear();
        let mut limited = (&mut reader).take(MAX_LINE);
        let read = tokio::select! {
            read = limited.read_until(b'\n', &mut line) => read,
            _ = stopped.wait_for(|stop| *stop) => return,
        };
        if !matches!(read, Ok(1..)) {
            return;
        }
        let Some(failure) = parse(&line) else {
            continue;
        };
        match record(&state, &failure).await {
            Ok(true) => tracing::info!(
                domain = failure.name,
                reason = failure.reason.as_str(),
                "caddy could not get a certificate"
            ),
            Ok(false) => {}
            Err(error) => tracing::error!(%error, "store an issuance error"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines of Caddy v2.11.9 against an ACME server that refused each name with one problem
    /// type, plus lines that are no failure.
    const SAMPLES: &str = include_str!("../../../../fixtures/caddy/obtain-errors.jsonl");

    fn sample(identifier: &str, contains: &str) -> &'static str {
        SAMPLES
            .lines()
            .find(|line| {
                line.contains(&format!("\"identifier\":\"{identifier}\""))
                    && line.contains(contains)
            })
            .unwrap()
    }

    #[test]
    fn reads_the_reason_of_each_problem_type() {
        for (name, reason) in [
            ("caa.test", IssuanceReason::Caa),
            ("rate.test", IssuanceReason::RateLimited),
            ("dns.test", IssuanceReason::ChallengeFailed),
            ("conn.test", IssuanceReason::ChallengeFailed),
            ("unauth.test", IssuanceReason::Unauthorized),
            ("weird.test", IssuanceReason::Other),
        ] {
            let line = sample(name, "\"error\":\"HTTP ");
            let failure = parse(line.as_bytes()).unwrap();
            assert_eq!((failure.name.as_str(), failure.reason), (name, reason));
        }
        let caa = parse(sample("caa.test", "\"error\":").as_bytes()).unwrap();
        assert_eq!(
            caa.message,
            "HTTP 403 urn:ietf:params:acme:error:caa - CAA record for caa.test prevents issuance"
        );
    }

    #[test]
    fn a_message_without_a_problem_type_is_other() {
        let failure = parse(sample("weird.test", "unexpected status").as_bytes()).unwrap();
        assert_eq!(failure.reason, IssuanceReason::Other);
        assert!(
            failure
                .message
                .starts_with("[weird.test] solving challenges")
        );
    }

    #[test]
    fn skips_lines_that_are_no_failure() {
        let failures: Vec<Failure> = SAMPLES
            .lines()
            .filter_map(|line| parse(line.as_bytes()))
            .collect();
        // Seven "could not get certificate" lines; not the info line, the "will retry" line
        // without a name, nor the ACME client's own line.
        assert_eq!(failures.len(), 7);
        assert_eq!(parse(b"not json"), None);
    }

    #[test]
    fn a_compound_problem_counts_by_its_subproblem() {
        let message = "HTTP 400 urn:ietf:params:acme:error:compound - errors, \
                       problem \"urn:ietf:params:acme:error:caa\": CAA forbids";
        assert_eq!(reason(message), IssuanceReason::Caa);
    }
}

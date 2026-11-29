use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Where a domain is in onboarding. See `docs/contracts/domain-lifecycle.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DomainState {
    PendingDns,
    Misconfigured,
    Issuing,
    Active,
    CertFailed,
}

impl DomainState {
    /// The value in the `state` column and on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingDns => "pending_dns",
            Self::Misconfigured => "misconfigured",
            Self::Issuing => "issuing",
            Self::Active => "active",
            Self::CertFailed => "cert_failed",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::PendingDns,
            Self::Misconfigured,
            Self::Issuing,
            Self::Active,
            Self::CertFailed,
        ]
        .into_iter()
        .find(|state| state.as_str() == name)
    }

    /// Whether Caddy may hold a certificate for the domain: the ask endpoint says yes.
    pub fn allows_tls(self) -> bool {
        matches!(self, Self::Issuing | Self::Active | Self::CertFailed)
    }
}

/// A domain in a list.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainSummary {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub name: String,
    pub include_www: bool,
    pub state: DomainState,
    /// false while the last DNS check did not pass. An active domain with false is shown as
    /// "Invalid configuration".
    pub dns_ok: bool,
    pub default_target: String,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub default_status: u16,
    pub rule_count: u32,
    /// Hits today so far (UTC).
    pub hits_today: u64,
    /// Hits per day for the last 30 days, oldest first, today last.
    pub hits_30d: Vec<u64>,
    pub created_at: i64,
}

/// One domain with its lifecycle details.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Domain {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub name: String,
    pub include_www: bool,
    pub state: DomainState,
    /// false while the last DNS check did not pass.
    pub dns_ok: bool,
    pub default_target: String,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub default_status: u16,
    pub default_keep_path: bool,
    pub default_keep_query: bool,
    pub rule_count: u32,
    pub created_at: i64,
    pub state_changed_at: i64,
    pub dns: DomainDns,
    pub certificate: DomainCertificate,
    /// true while another project claims this domain.
    pub transfer_pending: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainDns {
    pub checked_at: Option<i64>,
    pub next_check_at: Option<i64>,
    pub records: Vec<DnsRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainCertificate {
    pub checked_at: Option<i64>,
    pub not_after: Option<i64>,
    pub issuer: Option<String>,
    pub error: Option<CertError>,
    /// The last error Caddy logged while it tried to get a certificate. Cleared when the
    /// domain turns `active`.
    pub issuance_error: Option<IssuanceError>,
}

/// One failed attempt of Caddy to get a certificate, read from its `tls.obtain` or `tls.renew`
/// log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
pub struct IssuanceError {
    pub reason: IssuanceReason,
    /// Caddy's message as it logged it.
    pub message: String,
    pub failed_at: i64,
}

/// Why the certificate authority refused, from the ACME problem type in Caddy's message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IssuanceReason {
    /// A CAA record forbids the certificate authority to issue (`caa`).
    Caa,
    /// The certificate authority's rate limit was hit (`rateLimited`).
    RateLimited,
    /// The certificate authority could not look up or reach the domain (`dns`, `connection`,
    /// `tls`, `incorrectResponse`).
    ChallengeFailed,
    /// The challenge reached a server that did not answer it (`unauthorized`).
    Unauthorized,
    /// Any other problem, or a message without one.
    Other,
}

impl IssuanceReason {
    /// The value in the `issuance_reason` column and on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Caa => "caa",
            Self::RateLimited => "rate_limited",
            Self::ChallengeFailed => "challenge_failed",
            Self::Unauthorized => "unauthorized",
            Self::Other => "other",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::Caa,
            Self::RateLimited,
            Self::ChallengeFailed,
            Self::Unauthorized,
            Self::Other,
        ]
        .into_iter()
        .find(|reason| reason.as_str() == name)
    }
}

/// What the certificate check found when it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CertError {
    /// Caddy ended the handshake with an alert. Issuance failed or is still failing.
    HandshakeFailed,
    /// No certificate after 180 s.
    HandshakeTimeout,
    /// The certificate does not cover the name.
    NameMismatch,
    /// The certificate is outside its validity period.
    Expired,
}

impl CertError {
    /// The value in the `cert_error` column and on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HandshakeFailed => "handshake_failed",
            Self::HandshakeTimeout => "handshake_timeout",
            Self::NameMismatch => "name_mismatch",
            Self::Expired => "expired",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::HandshakeFailed,
            Self::HandshakeTimeout,
            Self::NameMismatch,
            Self::Expired,
        ]
        .into_iter()
        .find(|error| error.as_str() == name)
    }
}

/// One record of the expected records table of the lifecycle contract, with what the last
/// check found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
pub struct DnsRecord {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: DnsRecordType,
    /// Empty for an AAAA record that must not exist.
    pub expected: Vec<String>,
    pub found: Vec<String>,
    pub status: DnsRecordStatus,
    /// false while the two resolvers answer differently.
    pub resolvers_agree: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS, JsonSchema)]
pub enum DnsRecordType {
    A,
    #[serde(rename = "AAAA")]
    Aaaa,
    #[serde(rename = "CNAME")]
    Cname,
    #[serde(rename = "TXT")]
    Txt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DnsRecordStatus {
    Ok,
    Missing,
    Wrong,
    Unexpected,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DomainCreate {
    pub name: String,
    pub default_target: String,
    /// Defaults to true.
    #[serde(default)]
    #[ts(optional)]
    pub include_www: Option<bool>,
    /// Defaults to 301.
    #[serde(default)]
    #[ts(optional, type = "301 | 302 | 307 | 308")]
    pub default_status: Option<u16>,
    /// Defaults to false.
    #[serde(default)]
    #[ts(optional)]
    pub default_keep_path: Option<bool>,
    /// Defaults to false.
    #[serde(default)]
    #[ts(optional)]
    pub default_keep_query: Option<bool>,
}

/// Changes only the fields it names.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DomainUpdate {
    #[serde(default)]
    #[ts(optional)]
    pub default_target: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub include_www: Option<bool>,
    #[serde(default)]
    #[ts(optional, type = "301 | 302 | 307 | 308")]
    pub default_status: Option<u16>,
    #[serde(default)]
    #[ts(optional)]
    pub default_keep_path: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub default_keep_query: Option<bool>,
}

/// A claim on a domain another project holds, proven with a TXT record.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct Transfer {
    pub id: Uuid,
    pub domain_name: String,
    /// "incoming": this project claims the domain. "outgoing": another project claims a domain
    /// of this one.
    pub direction: TransferDirection,
    /// The TXT record to set. null on an outgoing transfer.
    pub record: Option<DnsRecord>,
    pub checked_at: Option<i64>,
    pub next_check_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransferDirection {
    Incoming,
    Outgoing,
}

/// The answer to adding a domain or checking a transfer: exactly one of the two is set.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct DomainOrTransfer {
    pub domain: Option<Domain>,
    pub transfer: Option<Transfer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DomainMove {
    pub project_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TestRequest {
    /// An absolute URL on the domain or its `www`, or a path starting with `/`.
    pub url: String,
}

/// How the live snapshot answers a URL.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct TestResult {
    pub normalized_path: String,
    pub matched: TestMatch,
    pub rule_id: Option<Uuid>,
    #[ts(type = "301 | 302 | 307 | 308")]
    pub status: u16,
    pub location: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TestMatch {
    Exact,
    Prefix,
    Regex,
    Default,
}

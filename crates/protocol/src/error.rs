use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::AccessRole;

/// Body of every error answer.
#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, JsonSchema)]
pub struct ErrorDetail {
    pub code: ErrorCode,
    pub message: String,
    /// The request field at fault, for example "target" or "rules[12].source".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub field: Option<String>,
    /// Only with `forbidden` from a role check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub required_role: Option<AccessRole>,
}

/// The error codes of the API contract, with their HTTP status in [`ErrorCode::status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadRequest,
    PasskeyFailed,
    Unauthenticated,
    Forbidden,
    BadOrigin,
    NotFound,
    EmailTaken,
    AlreadyMember,
    LastOwner,
    LastAdmin,
    LastPasskey,
    DomainExists,
    DomainConflict,
    RuleExists,
    LinkUsed,
    LinkRevoked,
    LinkExpired,
    TooLarge,
    Validation,
    RateLimited,
    Internal,
}

impl ErrorCode {
    pub fn status(self) -> u16 {
        match self {
            Self::BadRequest | Self::PasskeyFailed => 400,
            Self::Unauthenticated => 401,
            Self::Forbidden | Self::BadOrigin => 403,
            Self::NotFound => 404,
            Self::EmailTaken
            | Self::AlreadyMember
            | Self::LastOwner
            | Self::LastAdmin
            | Self::LastPasskey
            | Self::DomainExists
            | Self::DomainConflict
            | Self::RuleExists => 409,
            Self::LinkUsed | Self::LinkRevoked | Self::LinkExpired => 410,
            Self::TooLarge => 413,
            Self::Validation => 422,
            Self::RateLimited => 429,
            Self::Internal => 500,
        }
    }
}

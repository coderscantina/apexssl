use std::borrow::Cow;
use std::fmt;

use apexssl_engine::{ValidationCode, ValidationError};
use apexssl_protocol::{AccessRole, ErrorBody, ErrorCode, ErrorDetail};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// An error answer of the API contract: a code, a message, and the field or required role
/// when there is one.
#[derive(Debug)]
pub struct ApiError {
    code: ErrorCode,
    message: Cow<'static, str>,
    field: Option<String>,
    required_role: Option<AccessRole>,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<Cow<'static, str>>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
            required_role: None,
        }
    }

    pub fn code(&self) -> ErrorCode {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }

    /// The same error with its field renamed.
    pub fn map_field(mut self, rename: impl FnOnce(&str) -> String) -> Self {
        self.field = self.field.as_deref().map(rename);
        self
    }

    pub fn unauthenticated() -> Self {
        Self::new(ErrorCode::Unauthenticated, "sign in or send an API token")
    }

    pub fn not_found() -> Self {
        Self::new(ErrorCode::NotFound, "not found")
    }

    /// A role check failed. `None` for user-only calls, which name no role.
    pub fn forbidden(required: Option<AccessRole>) -> Self {
        Self {
            required_role: required,
            ..Self::new(ErrorCode::Forbidden, "your role does not allow this")
        }
    }

    pub fn bad_request(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    pub fn validation(field: &str, message: impl Into<Cow<'static, str>>) -> Self {
        Self {
            field: Some(field.to_owned()),
            ..Self::new(ErrorCode::Validation, message)
        }
    }

    /// Names the request field at fault.
    pub fn with_field(mut self, field: &str) -> Self {
        self.field = Some(field.to_owned());
        self
    }

    pub fn passkey_failed() -> Self {
        Self::new(
            ErrorCode::PasskeyFailed,
            "the passkey could not be verified, start again",
        )
    }

    /// Logs `error` and answers 500 without its details.
    pub fn internal(error: impl fmt::Display) -> Self {
        tracing::error!(%error, "request failed");
        Self::new(ErrorCode::Internal, "internal error")
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::internal(error)
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::internal(format!("{error:#}"))
    }
}

/// `rule_exists` answers 409, every other engine problem 422 `validation`.
impl From<ValidationError> for ApiError {
    fn from(error: ValidationError) -> Self {
        let code = match error.code {
            ValidationCode::RuleExists => ErrorCode::RuleExists,
            _ => ErrorCode::Validation,
        };
        Self::new(code, error.code.to_string()).with_field(&error.field)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.code.status())
            .expect("every error code maps to a valid status");
        let body = ErrorBody {
            error: ErrorDetail {
                code: self.code,
                message: self.message.into_owned(),
                field: self.field,
                required_role: self.required_role,
            },
        };
        (status, Json(body)).into_response()
    }
}

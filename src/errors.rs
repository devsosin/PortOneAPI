//! Crate-level error type.
//!
//! [`Error`] is what every public call returns. Features whose failures need more detail
//! (`cancel`, `payment` pre-register, `receipt`, `b2b`, `webhook`) define their own error enum next to the feature and convert it
//! into [`Error`] with `From`.

use reqwest::StatusCode;
use serde::Deserialize;
use thiserror::Error;

use crate::features::{
    b2b::B2bError, cancel::CancelError, payment::PreRegisterPaymentError, receipt::ReceiptError,
    webhook::WebhookError,
};

/// PG provider codes that mean "already cancelled at the PG" (KG Inicis `500626`, "기 취소 거래").
/// PG codes are not standardized across PGs: add one per confirmed case, never guess.
pub const PG_ALREADY_CANCELLED_CODES: &[&str] = &["500626"];

/// PG provider messages (substring match) that mean "already cancelled at the PG".
pub const PG_ALREADY_CANCELLED_MESSAGES: &[&str] = &["기 취소 거래"];

/// Result alias used by every request method.
pub type Result<T> = std::result::Result<T, Error>;

/// Former name of [`Error`], kept so existing code keeps compiling.
pub type ClientError = Error;

/// Any failure of this crate.
///
/// Reactions: `ReqwestError` (network/timeout) may be retried only for reads or requests
/// sent with an idempotency key; `AuthError` and `PortOneError::Unauthorized`/`Forbidden`
/// mean the API key must be fixed; `Webhook` means the message must be rejected.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("Reqwest error: {0}")]
    ReqwestError(#[from] reqwest::Error),

    #[error("Authentication failed: {0}")]
    AuthError(#[from] AuthError),

    #[error("PortOne error: {0}")]
    PortOneError(#[from] PortOneError),

    #[error("Cancel error: {0}")]
    Cancel(#[from] CancelError),

    #[error("Pre-register payment error: {0}")]
    PreRegisterPayment(#[from] PreRegisterPaymentError),

    #[error("Cash receipt error: {0}")]
    Receipt(#[from] ReceiptError),

    #[error("Webhook error: {0}")]
    Webhook(#[from] WebhookError),

    #[error("B2B error: {0}")]
    B2b(#[from] B2bError),

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl Error {
    /// `true` when the payment is already cancelled: `PAYMENT_ALREADY_CANCELLED`, or a PG provider
    /// error that means so (see [`PortOneError::is_pg_already_cancelled`]).
    pub fn is_already_cancelled(&self) -> bool {
        match self {
            Self::Cancel(CancelError::PaymentAlreadyCancelledError) => true,
            Self::PortOneError(e) => e.is_pg_already_cancelled(),
            _ => false,
        }
    }
}

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid token")]
    InvalidTokenInfo,
}

/// Error responses shared by every endpoint. Endpoint specific rejections are
/// [`PortOneError::Unclassified`] until the feature turns them into its own error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PortOneError {
    #[error("Invalid Request Body")]
    InvalidRequestError, // 400

    #[error("Unauthorized")]
    UnauthorizedError, // 401

    #[error("Forbidden Request")]
    ForbiddenError, // 403

    #[error("Payment Not Found")]
    PaymentNotFoundError, // 404

    #[error("Idempotent request is still outstanding")]
    IdempotencyOutstandingRequestError, // 409

    #[error("PG provider error: {code:?} {message:?}")]
    PgProviderError {
        code: Option<String>,
        message: Option<String>,
    }, // 502

    /// The body named an error `type` that is not shared by all endpoints.
    #[error("Unclassified PortOne error: {kind} (status {status})")]
    Unclassified { status: u16, kind: String },

    #[error("Unknown")]
    UnknownError,
}

impl PortOneError {
    /// `true` when a PG provider error says the transaction was already cancelled at the PG
    /// (see [`PG_ALREADY_CANCELLED_CODES`] / [`PG_ALREADY_CANCELLED_MESSAGES`]).
    pub fn is_pg_already_cancelled(&self) -> bool {
        let Self::PgProviderError { code, message } = self else {
            return false;
        };
        code.as_deref()
            .is_some_and(|c| PG_ALREADY_CANCELLED_CODES.contains(&c.trim()))
            || message
                .as_deref()
                .is_some_and(|m| PG_ALREADY_CANCELLED_MESSAGES.iter().any(|p| m.contains(p)))
    }

    /// 상태 코드와 오류 응답 본문(`{"type": ...}`)으로 오류를 구분한다.
    /// 본문이 없으면 상태 코드만으로 매핑하고, 공통이 아닌 `type` 은 [`Self::Unclassified`] 로 둔다.
    pub fn from_response(code: StatusCode, body: &str) -> Self {
        let Some(parsed) = serde_json::from_str::<ErrorBody>(body).ok() else {
            return code.into();
        };

        match parsed.r#type {
            Some(kind) => match type_key(&kind).as_str() {
                "INVALIDREQUEST" => Self::InvalidRequestError,
                "UNAUTHORIZED" => Self::UnauthorizedError,
                "FORBIDDEN" => Self::ForbiddenError,
                "PAYMENTNOTFOUND" => Self::PaymentNotFoundError,
                "IDEMPOTENCYOUTSTANDINGREQUEST" => Self::IdempotencyOutstandingRequestError,
                "PGPROVIDER" => Self::PgProviderError {
                    code: parsed.pg_code,
                    message: parsed.pg_message,
                },
                _ => Self::Unclassified {
                    status: code.as_u16(),
                    kind,
                },
            },
            None => code.into(),
        }
    }
}

impl From<StatusCode> for PortOneError {
    fn from(code: StatusCode) -> Self {
        match code.as_u16() {
            400 => Self::InvalidRequestError,
            401 => Self::UnauthorizedError,
            403 => Self::ForbiddenError,
            404 => Self::PaymentNotFoundError,
            502 => Self::PgProviderError {
                code: None,
                message: None,
            },
            _ => Self::UnknownError,
        }
    }
}

/// Comparison key of an error `type`: letters and digits, upper case, without a trailing `ERROR`.
///
/// The REST API sends `PG_PROVIDER` / `PAYMENT_ALREADY_CANCELLED` while the docs and the
/// console GraphQL name them `PgProviderError` / `PaymentAlreadyCancelledError`; both give the
/// same key (`PGPROVIDER`, `PAYMENTALREADYCANCELLED`).
pub(crate) fn type_key(kind: &str) -> String {
    let key: String = kind
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    key.strip_suffix("ERROR").map(str::to_owned).unwrap_or(key)
}

#[derive(Debug, Deserialize)]
struct ErrorBody {
    r#type: Option<String>,
    #[serde(rename = "pgCode")]
    pg_code: Option<String>,
    #[serde(rename = "pgMessage")]
    pg_message: Option<String>,
}

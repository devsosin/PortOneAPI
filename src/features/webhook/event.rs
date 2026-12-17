//! Tax invoice webhook payload (`docs/rest-v2/webhook/platform-webhook-tax-invoice.md`).
//!
//! The body is `{ "type", "timestamp", "data" }`. Unknown `type` and `status` values are kept as
//! [`TaxInvoiceEventType::Unknown`] / [`TaxInvoiceStatus::Unknown`] and must not be treated as success.

use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::errors::WebhookError;
use crate::features::tax_invoice::dto::common::TaxInvoiceStatus;

/// Event that triggered the webhook (`TaxInvoice.*`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
#[non_exhaustive]
pub enum TaxInvoiceEventType {
    /// `TaxInvoice.Requested`: 역발행 요청 완료
    Requested,
    /// `TaxInvoice.Issued`: 공급자가 발행 승인
    Issued,
    /// `TaxInvoice.RequestCancelled`: 공급받는자가 역발행 요청 취소
    RequestCancelled,
    /// `TaxInvoice.IssuanceCancelled`: 공급자가 역발행 승인 이후 취소
    IssuanceCancelled,
    /// `TaxInvoice.Refused`: 공급자가 역발행 요청 거부
    Refused,
    /// `TaxInvoice.SendingCompleted`: 국세청 전송 완료
    SendingCompleted,
    /// `TaxInvoice.Manual`: 수동 웹훅 재발송
    Manual,
    /// A `type` this crate does not know; carries the raw value.
    Unknown(String),
}

impl From<String> for TaxInvoiceEventType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "TaxInvoice.Requested" => Self::Requested,
            "TaxInvoice.Issued" => Self::Issued,
            "TaxInvoice.RequestCancelled" => Self::RequestCancelled,
            "TaxInvoice.IssuanceCancelled" => Self::IssuanceCancelled,
            "TaxInvoice.Refused" => Self::Refused,
            "TaxInvoice.SendingCompleted" => Self::SendingCompleted,
            "TaxInvoice.Manual" => Self::Manual,
            _ => Self::Unknown(value),
        }
    }
}

/// `data` of a tax invoice webhook.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxInvoiceEventData {
    pub tax_invoice_id: String,
    pub supplier_document_key: String,
    pub recipient_document_key: String,
    pub status: TaxInvoiceStatus,
    /// 공급자 사업자등록번호
    pub supplier_brn: String,
    /// 합계금액
    pub total_amount: i64,
    /// 공급가액
    pub total_supply_amount: i64,
    /// 세액
    pub total_tax_amount: i64,
}

/// A parsed tax invoice webhook body.
#[derive(Debug, Clone, Deserialize)]
pub struct TaxInvoiceEvent {
    #[serde(rename = "type")]
    pub event_type: TaxInvoiceEventType,
    pub timestamp: DateTime<Utc>,
    pub data: TaxInvoiceEventData,
}

impl TaxInvoiceEvent {
    /// Parses the raw body without checking any signature.
    ///
    /// Lower-level helper for bodies that were already verified. For incoming deliveries use
    /// `WebhookVerifier::verify_and_parse_tax_invoice`, which verifies first and then calls this.
    pub fn parse(body: &[u8]) -> Result<Self, WebhookError> {
        serde_json::from_slice(body).map_err(|_| WebhookError::InvalidPayload)
    }
}

/// Event that triggered a payment / billing key webhook (`Transaction.*`, `BillingKey.*`;
/// `docs/rest-v2/webhook/webhook.md`, version `2024-04-25`).
///
/// A `type` this crate does not know is kept as [`Self::Unknown`]; the docs say to ignore such
/// messages, and it is never a success event.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
#[non_exhaustive]
pub enum PaymentEventType {
    /// `Transaction.Ready`: 결제창이 열렸을 때
    Ready,
    /// `Transaction.Paid`: 결제(예약 결제 포함)가 승인되었을 때
    Paid,
    /// `Transaction.VirtualAccountIssued`: 가상계좌가 발급되었을 때
    VirtualAccountIssued,
    /// `Transaction.PartialCancelled`: 결제가 부분 취소되었을 때
    PartialCancelled,
    /// `Transaction.Cancelled`: 결제가 완전 취소되었을 때
    Cancelled,
    /// `Transaction.Failed`: 결제가 실패했을 때
    Failed,
    /// `Transaction.PayPending`: 결제 승인 대기 상태가 되었을 때
    PayPending,
    /// `Transaction.CancelPending`: 비동기 결제 취소를 요청했을 때
    CancelPending,
    /// `Transaction.DisputeCreated`: 분쟁이 발생되었을 때
    DisputeCreated,
    /// `Transaction.DisputeResolved`: 분쟁이 해소되었을 때
    DisputeResolved,
    /// `BillingKey.Ready`
    BillingKeyReady,
    /// `BillingKey.Issued`
    BillingKeyIssued,
    /// `BillingKey.Failed`
    BillingKeyFailed,
    /// `BillingKey.Deleted`
    BillingKeyDeleted,
    /// `BillingKey.Updated`
    BillingKeyUpdated,
    /// A `type` this crate does not know; carries the raw value.
    Unknown(String),
}

impl PaymentEventType {
    /// `true` for `Transaction.*` events, whose `data` carries `paymentId` and `transactionId`.
    pub fn is_transaction(&self) -> bool {
        matches!(
            self,
            Self::Ready
                | Self::Paid
                | Self::VirtualAccountIssued
                | Self::PartialCancelled
                | Self::Cancelled
                | Self::Failed
                | Self::PayPending
                | Self::CancelPending
                | Self::DisputeCreated
                | Self::DisputeResolved
        )
    }
}

impl From<String> for PaymentEventType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "Transaction.Ready" => Self::Ready,
            "Transaction.Paid" => Self::Paid,
            "Transaction.VirtualAccountIssued" => Self::VirtualAccountIssued,
            "Transaction.PartialCancelled" => Self::PartialCancelled,
            "Transaction.Cancelled" => Self::Cancelled,
            "Transaction.Failed" => Self::Failed,
            "Transaction.PayPending" => Self::PayPending,
            "Transaction.CancelPending" => Self::CancelPending,
            "Transaction.DisputeCreated" => Self::DisputeCreated,
            "Transaction.DisputeResolved" => Self::DisputeResolved,
            "BillingKey.Ready" => Self::BillingKeyReady,
            "BillingKey.Issued" => Self::BillingKeyIssued,
            "BillingKey.Failed" => Self::BillingKeyFailed,
            "BillingKey.Deleted" => Self::BillingKeyDeleted,
            "BillingKey.Updated" => Self::BillingKeyUpdated,
            _ => Self::Unknown(value),
        }
    }
}

/// `data` of a payment webhook. Unknown fields are ignored.
///
/// For `Transaction.*` events `payment_id` and `transaction_id` are always `Some` (a body without
/// them is rejected as `InvalidPayload`). `billing_key` is set for `BillingKey.*` events.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PaymentEventData {
    pub store_id: Option<String>,
    /// 고객사에서 채번한 결제 건 번호
    pub payment_id: Option<String>,
    /// 포트원에서 채번한 결제 시도 번호
    pub transaction_id: Option<String>,
    /// 취소 고유 번호. `PartialCancelled`, `Cancelled`, `CancelPending` 일 때 존재
    pub cancellation_id: Option<String>,
    pub billing_key: Option<String>,
}

/// A parsed payment webhook body. The body is untrusted until the signature is verified; look the
/// payment up through the API before acting on it.
#[derive(Debug, Clone, Deserialize)]
pub struct PaymentEvent {
    #[serde(rename = "type")]
    pub event_type: PaymentEventType,
    pub timestamp: DateTime<Utc>,
    #[serde(default)]
    pub data: PaymentEventData,
}

impl PaymentEvent {
    /// Parses the raw body without checking any signature.
    ///
    /// Lower-level helper for bodies that were already verified. For incoming deliveries use
    /// `WebhookVerifier::verify_and_parse_payment`, which verifies first and then calls this.
    pub fn parse(body: &[u8]) -> Result<Self, WebhookError> {
        let event: Self = serde_json::from_slice(body).map_err(|_| WebhookError::InvalidPayload)?;
        if event.event_type.is_transaction()
            && (event.data.payment_id.is_none() || event.data.transaction_id.is_none())
        {
            return Err(WebhookError::InvalidPayload);
        }
        Ok(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = r#"{
        "type": "TaxInvoice.SendingCompleted",
        "timestamp": "2025-03-20T14:25:10Z",
        "data": {
            "taxInvoiceId": "txi-test", "supplierDocumentKey": "sdk-test",
            "recipientDocumentKey": "rdk-test", "status": "SENDING_COMPLETED",
            "supplierBrn": "1234567890", "totalAmount": 110000,
            "totalSupplyAmount": 100000, "totalTaxAmount": 10000
        }
    }"#;

    #[test]
    fn parses_documented_example() {
        let e = TaxInvoiceEvent::parse(BODY.as_bytes()).unwrap();
        assert_eq!(e.event_type, TaxInvoiceEventType::SendingCompleted);
        assert_eq!(e.data.status, TaxInvoiceStatus::SendingCompleted);
        assert_eq!(e.data.total_amount, 110000);
        assert_eq!(e.timestamp.to_rfc3339(), "2025-03-20T14:25:10+00:00");
    }

    #[test]
    fn all_documented_types_are_known() {
        for (raw, want) in [
            ("TaxInvoice.Requested", TaxInvoiceEventType::Requested),
            ("TaxInvoice.Issued", TaxInvoiceEventType::Issued),
            (
                "TaxInvoice.RequestCancelled",
                TaxInvoiceEventType::RequestCancelled,
            ),
            (
                "TaxInvoice.IssuanceCancelled",
                TaxInvoiceEventType::IssuanceCancelled,
            ),
            ("TaxInvoice.Refused", TaxInvoiceEventType::Refused),
            ("TaxInvoice.Manual", TaxInvoiceEventType::Manual),
        ] {
            assert_eq!(TaxInvoiceEventType::from(raw.to_string()), want);
        }
    }

    #[test]
    fn unknown_type_and_status_stay_unknown() {
        let body = BODY
            .replace("TaxInvoice.SendingCompleted", "TaxInvoice.Brand")
            .replace("SENDING_COMPLETED", "BRAND_NEW");
        let e = TaxInvoiceEvent::parse(body.as_bytes()).unwrap();
        assert_eq!(
            e.event_type,
            TaxInvoiceEventType::Unknown("TaxInvoice.Brand".into())
        );
        assert_eq!(e.data.status, TaxInvoiceStatus::Unknown);
    }

    #[test]
    fn rejects_malformed_payload() {
        assert_eq!(
            TaxInvoiceEvent::parse(b"{}").unwrap_err(),
            WebhookError::InvalidPayload
        );
        assert_eq!(
            TaxInvoiceEvent::parse(b"not json").unwrap_err(),
            WebhookError::InvalidPayload
        );
    }

    const PAY_BODY: &str = r#"{
        "type": "Transaction.Cancelled",
        "timestamp": "2024-04-25T10:00:00.000Z",
        "data": {
            "paymentId": "example-payment-id",
            "storeId": "store-ae356798-3d20-4969-b739-14c6b0e1a667",
            "transactionId": "55451513-9763-4a7a-bb43-78a4c65be843",
            "cancellationId": "0cdd91e9-4e7c-44a3-a72e-1a6511826c2b",
            "newField": 1
        }
    }"#;

    #[test]
    fn parses_documented_payment_example() {
        let e = PaymentEvent::parse(PAY_BODY.as_bytes()).unwrap();
        assert_eq!(e.event_type, PaymentEventType::Cancelled);
        assert_eq!(e.data.payment_id.as_deref(), Some("example-payment-id"));
        assert_eq!(
            e.data.cancellation_id.as_deref(),
            Some("0cdd91e9-4e7c-44a3-a72e-1a6511826c2b")
        );
        assert_eq!(e.timestamp.to_rfc3339(), "2024-04-25T10:00:00+00:00");
    }

    #[test]
    fn cancellation_id_is_optional() {
        let body = r#"{"type":"Transaction.Paid","timestamp":"2024-04-25T10:00:00Z",
            "data":{"storeId":"s","paymentId":"p","transactionId":"t"}}"#;
        let e = PaymentEvent::parse(body.as_bytes()).unwrap();
        assert_eq!(e.event_type, PaymentEventType::Paid);
        assert_eq!(e.data.cancellation_id, None);
    }

    #[test]
    fn all_documented_payment_types_are_known() {
        for (raw, want) in [
            ("Transaction.Ready", PaymentEventType::Ready),
            ("Transaction.Paid", PaymentEventType::Paid),
            (
                "Transaction.VirtualAccountIssued",
                PaymentEventType::VirtualAccountIssued,
            ),
            (
                "Transaction.PartialCancelled",
                PaymentEventType::PartialCancelled,
            ),
            ("Transaction.Cancelled", PaymentEventType::Cancelled),
            ("Transaction.Failed", PaymentEventType::Failed),
            ("Transaction.PayPending", PaymentEventType::PayPending),
            ("Transaction.CancelPending", PaymentEventType::CancelPending),
            (
                "Transaction.DisputeCreated",
                PaymentEventType::DisputeCreated,
            ),
            (
                "Transaction.DisputeResolved",
                PaymentEventType::DisputeResolved,
            ),
            ("BillingKey.Ready", PaymentEventType::BillingKeyReady),
            ("BillingKey.Issued", PaymentEventType::BillingKeyIssued),
            ("BillingKey.Failed", PaymentEventType::BillingKeyFailed),
            ("BillingKey.Deleted", PaymentEventType::BillingKeyDeleted),
            ("BillingKey.Updated", PaymentEventType::BillingKeyUpdated),
        ] {
            assert_eq!(PaymentEventType::from(raw.to_string()), want, "{raw}");
        }
    }

    #[test]
    fn unknown_payment_type_stays_unknown() {
        let body = r#"{"type":"Transaction.Brand","timestamp":"2024-04-25T10:00:00Z","data":{}}"#;
        let e = PaymentEvent::parse(body.as_bytes()).unwrap();
        assert_eq!(
            e.event_type,
            PaymentEventType::Unknown("Transaction.Brand".into())
        );
        assert!(!e.event_type.is_transaction());
    }

    #[test]
    fn billing_key_event_needs_no_payment_id() {
        let body = r#"{"type":"BillingKey.Issued","timestamp":"2024-04-25T10:00:00Z",
            "data":{"storeId":"s","billingKey":"bk"}}"#;
        let e = PaymentEvent::parse(body.as_bytes()).unwrap();
        assert_eq!(e.data.billing_key.as_deref(), Some("bk"));
    }

    #[test]
    fn transaction_event_without_ids_is_invalid() {
        let body = r#"{"type":"Transaction.Paid","timestamp":"2024-04-25T10:00:00Z","data":{"storeId":"s"}}"#;
        assert_eq!(
            PaymentEvent::parse(body.as_bytes()).unwrap_err(),
            WebhookError::InvalidPayload
        );
        assert_eq!(
            PaymentEvent::parse(b"not json").unwrap_err(),
            WebhookError::InvalidPayload
        );
    }
}

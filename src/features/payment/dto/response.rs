use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};

/// 결제 건 상태 (`docs/rest-v2/payment/payment.md` 의 `Payment` `status`, `PaymentStatus`).
///
/// 문서에 없는 값은 원문을 담은 `Unknown` 이며 결제 완료로 취급하지 않는다.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaymentStatus {
    Ready,
    Pending,
    PayPending,
    VirtualAccountIssued,
    Paid,
    Failed,
    PartialCancelled,
    Cancelled,
    Unknown(String),
}

impl PaymentStatus {
    pub fn from_api(value: &str) -> Self {
        match value {
            "READY" => Self::Ready,
            "PENDING" => Self::Pending,
            "PAY_PENDING" => Self::PayPending,
            "VIRTUAL_ACCOUNT_ISSUED" => Self::VirtualAccountIssued,
            "PAID" => Self::Paid,
            "FAILED" => Self::Failed,
            "PARTIAL_CANCELLED" => Self::PartialCancelled,
            "CANCELLED" => Self::Cancelled,
            other => Self::Unknown(other.to_owned()),
        }
    }

    /// 결제 완료(`PAID`)일 때만 `true`. 알 수 없는 상태는 `false`.
    pub fn is_paid(&self) -> bool {
        matches!(self, Self::Paid)
    }
}

impl<'de> Deserialize<'de> for PaymentStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from_api(&raw))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentDetailData {
    id: String,
    status: PaymentStatus,
    transaction_id: String,
    merchant_id: String,
    store_id: String,

    order_name: String,

    requested_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,

    amount: PaymentAmount,
    currency: String,

    customer: Customer,

    #[serde(default)]
    receipt_url: Option<String>,
    #[serde(default)]
    receipt_url_without_authentication: Option<String>,
}

impl PaymentDetailData {
    pub fn get_id(&self) -> &str {
        &self.id
    }
    /// 결제 완료(`PAID`)인지. 그 밖의 상태와 알 수 없는 값은 `false`.
    pub fn check_status(&self) -> bool {
        self.status.is_paid()
    }
    pub fn get_status(&self) -> &PaymentStatus {
        &self.status
    }
    pub fn get_total_amount(&self) -> i64 {
        self.amount.total
    }
    pub fn get_order_name(&self) -> &str {
        &self.order_name
    }
    pub fn get_customer_name(&self) -> Option<&str> {
        self.customer.name.as_deref()
    }
    pub fn get_customer_email(&self) -> Option<&str> {
        self.customer.email.as_deref()
    }
    pub fn get_updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
    pub fn get_transaction_id(&self) -> &str {
        &self.transaction_id
    }
    pub fn get_merchant_id(&self) -> &str {
        &self.merchant_id
    }
    pub fn get_store_id(&self) -> &str {
        &self.store_id
    }
    pub fn get_requested_at(&self) -> DateTime<Utc> {
        self.requested_at
    }
    pub fn get_currency(&self) -> &str {
        &self.currency
    }
    pub fn get_customer_id(&self) -> Option<&str> {
        self.customer.id.as_deref()
    }
    pub fn get_receipt_url(&self) -> Option<&str> {
        self.receipt_url.as_deref()
    }
    pub fn get_receipt_url_without_authentication(&self) -> Option<&str> {
        self.receipt_url_without_authentication.as_deref()
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentAmount {
    pub total: i64,
    pub tax_free: i64,
    /// 문서상 선택값: 없으면 0.
    #[serde(default)]
    pub vat: i64,
    /// 문서상 선택값: 없으면 0.
    #[serde(default)]
    pub supply: i64,
    pub discount: i64,
    pub paid: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    id: Option<String>,
    name: Option<String>,
    email: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn base() -> Value {
        json!({
            "id": "pay-1",
            "status": "PAID",
            "transactionId": "tx-1",
            "merchantId": "m-1",
            "storeId": "s-1",
            "orderName": "order",
            "requestedAt": "2024-01-01T00:00:00Z",
            "updatedAt": "2024-01-01T00:00:00Z",
            "amount": {"total": 1000, "taxFree": 0, "vat": 91, "supply": 909, "discount": 0, "paid": 1000},
            "currency": "KRW",
            "customer": {}
        })
    }

    fn with_status(status: &str) -> Value {
        let mut v = base();
        v["status"] = json!(status);
        v
    }

    #[test]
    fn every_documented_status_parses_and_only_paid_is_success() {
        let cases = [
            ("READY", PaymentStatus::Ready),
            ("PENDING", PaymentStatus::Pending),
            ("PAY_PENDING", PaymentStatus::PayPending),
            (
                "VIRTUAL_ACCOUNT_ISSUED",
                PaymentStatus::VirtualAccountIssued,
            ),
            ("PAID", PaymentStatus::Paid),
            ("FAILED", PaymentStatus::Failed),
            ("PARTIAL_CANCELLED", PaymentStatus::PartialCancelled),
            ("CANCELLED", PaymentStatus::Cancelled),
        ];
        for (raw, expected) in cases {
            let d: PaymentDetailData = serde_json::from_value(with_status(raw)).unwrap();
            assert_eq!(d.get_status(), &expected, "{raw}");
            assert_eq!(d.check_status(), raw == "PAID", "{raw}");
        }
    }

    #[test]
    fn unknown_status_is_kept_and_never_success() {
        let d: PaymentDetailData = serde_json::from_value(with_status("SOMETHING_NEW")).unwrap();
        assert_eq!(
            d.get_status(),
            &PaymentStatus::Unknown("SOMETHING_NEW".into())
        );
        assert!(!d.check_status());
    }

    #[test]
    fn non_paid_response_without_paid_only_fields_is_parsed() {
        // READY 응답에는 paidAt·channel·receiptUrl 이 없고 amount 의 vat·supply 도 없을 수 있다.
        let mut v = with_status("READY");
        v["amount"] = json!({"total": 1000, "taxFree": 1000, "discount": 0, "paid": 0});
        let d: PaymentDetailData = serde_json::from_value(v).unwrap();
        assert_eq!(d.get_status(), &PaymentStatus::Ready);
        assert_eq!(d.get_total_amount(), 1000);
    }

    #[test]
    fn port_one_response_keeps_non_paid_payment_as_some() {
        use crate::types::PortOneResponse;
        for status in [
            "READY",
            "VIRTUAL_ACCOUNT_ISSUED",
            "FAILED",
            "PAY_PENDING",
            "CANCELLED",
            "PARTIAL_CANCELLED",
            "WHATEVER",
        ] {
            let r: PortOneResponse<PaymentDetailData> =
                serde_json::from_value(with_status(status)).unwrap();
            let data = r.get_data().expect(status);
            assert!(!data.check_status(), "{status}");
        }
    }

    #[test]
    fn receipt_urls_are_read_when_present() {
        let mut v = base();
        v["receiptUrl"] = json!("https://example.com/r/1");
        v["receiptUrlWithoutAuthentication"] = json!("https://example.com/r/2");
        let d: PaymentDetailData = serde_json::from_value(v).unwrap();
        assert_eq!(d.get_receipt_url(), Some("https://example.com/r/1"));
        assert_eq!(
            d.get_receipt_url_without_authentication(),
            Some("https://example.com/r/2")
        );
    }

    #[test]
    fn receipt_urls_default_to_none_when_absent() {
        let d: PaymentDetailData = serde_json::from_value(base()).unwrap();
        assert_eq!(d.get_receipt_url(), None);
        assert_eq!(d.get_receipt_url_without_authentication(), None);
    }
}

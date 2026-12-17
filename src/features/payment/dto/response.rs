use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::method::{EasyPayProvider, PaymentMethod};
use crate::features::receipt::dto::response::SelectedChannel;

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

    /// 결제수단. 모르는 `type` 이면 `Unknown`, 없으면 `None`.
    #[serde(default, deserialize_with = "lenient_method")]
    method: Option<PaymentMethod>,
    /// 결제 채널. 읽을 수 없는 형태면 `None`.
    #[serde(default, deserialize_with = "lenient")]
    channel: Option<SelectedChannel>,
    #[serde(default)]
    paid_at: Option<DateTime<Utc>>,
    #[serde(default)]
    custom_data: Option<String>,
    #[serde(default, deserialize_with = "lenient_cancellations")]
    cancellations: Vec<PaymentCancellationInfo>,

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
    pub fn get_method(&self) -> Option<&PaymentMethod> {
        self.method.as_ref()
    }
    /// 간편결제일 때 결제사.
    pub fn get_easy_pay_provider(&self) -> Option<&EasyPayProvider> {
        self.method
            .as_ref()
            .and_then(PaymentMethod::easy_pay_provider)
    }
    pub fn get_channel(&self) -> Option<&SelectedChannel> {
        self.channel.as_ref()
    }
    pub fn get_paid_at(&self) -> Option<DateTime<Utc>> {
        self.paid_at
    }
    pub fn get_custom_data(&self) -> Option<&str> {
        self.custom_data.as_deref()
    }
    pub fn get_cancellations(&self) -> &[PaymentCancellationInfo] {
        &self.cancellations
    }
    /// 총 취소 금액 (`amount.cancelled`). 없으면 0.
    pub fn get_cancelled_amount(&self) -> i64 {
        self.amount.cancelled
    }
    /// 총 취소 금액 중 면세액 (`amount.cancelledTaxFree`). 없으면 0.
    pub fn get_cancelled_tax_free_amount(&self) -> i64 {
        self.amount.cancelled_tax_free
    }
    /// 취소되지 않고 남은 결제 금액 (`paid - cancelled`).
    pub fn get_remaining_amount(&self) -> i64 {
        self.amount.paid - self.amount.cancelled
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
    /// 총 취소 금액. 없으면 0.
    #[serde(default)]
    pub cancelled: i64,
    /// 총 취소 금액 중 면세액. 없으면 0.
    #[serde(default)]
    pub cancelled_tax_free: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    id: Option<String>,
    name: Option<String>,
    email: Option<String>,
}

/// 결제 건에 담긴 취소 내역의 상태. 문서에 없는 값은 `Unknown` 이며 취소 성공으로 취급하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PaymentCancellationState {
    Failed,
    Requested,
    Succeeded,
    #[serde(other)]
    Unknown,
}

/// 결제 조회 응답의 취소 내역 (`PaymentCancellation`).
///
/// 취소 API 응답용 `cancel::dto::PaymentCancellation` 과 달리 모르는 상태도 받아 낸다.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentCancellationInfo {
    pub id: String,
    pub status: PaymentCancellationState,
    pub pg_cancellation_id: Option<String>,
    pub total_amount: i64,
    pub tax_free_amount: i64,
    pub vat_amount: i64,
    pub easy_pay_discount_amount: Option<i64>,
    pub reason: String,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub requested_at: DateTime<Utc>,
    pub receipt_url: Option<String>,
}

impl PaymentCancellationInfo {
    pub fn is_succeeded(&self) -> bool {
        self.status == PaymentCancellationState::Succeeded
    }
}

/// 선택 필드를 읽을 수 없으면 `None` (조회 응답 전체를 버리지 않는다).
fn lenient<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: for<'a> Deserialize<'a>,
{
    let raw = Option::<Value>::deserialize(deserializer)?;
    Ok(raw.and_then(|v| serde_json::from_value(v).ok()))
}

/// 결제수단이 있는데 읽을 수 없으면 `Unknown`.
fn lenient_method<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<PaymentMethod>, D::Error> {
    let raw = Option::<Value>::deserialize(deserializer)?;
    Ok(raw.map(|v| serde_json::from_value(v).unwrap_or(PaymentMethod::Unknown)))
}

/// 취소 내역 중 읽을 수 없는 항목은 건너뛴다.
fn lenient_cancellations<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<PaymentCancellationInfo>, D::Error> {
    let raw = Option::<Vec<Value>>::deserialize(deserializer)?;
    Ok(raw
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::features::payment::dto::method::EasyPayMethod;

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

    fn paid_with(extra: Value) -> PaymentDetailData {
        let mut v = base();
        for (k, val) in extra.as_object().unwrap() {
            v[k] = val.clone();
        }
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn easy_pay_method_provider_and_inner_method_are_read() {
        let d = paid_with(json!({"method": {
            "type": "PaymentMethodEasyPay",
            "provider": "KAKAOPAY",
            "easyPayMethod": {"type": "PaymentMethodCard", "card": {"issuer": "X", "number": "1234****"}, "approvalNumber": "99"}
        }}));
        assert_eq!(d.get_easy_pay_provider(), Some(&EasyPayProvider::Kakaopay));
        let Some(PaymentMethod::EasyPay(e)) = d.get_method() else {
            panic!("not easy pay")
        };
        let Some(EasyPayMethod::Card(c)) = &e.easy_pay_method else {
            panic!("not card")
        };
        assert_eq!(c.approval_number.as_deref(), Some("99"));
    }

    #[test]
    fn unknown_easy_pay_provider_and_inner_method_do_not_break_parsing() {
        let d = paid_with(json!({"method": {
            "type": "PaymentMethodEasyPay", "provider": "NEWPAY",
            "easyPayMethod": {"type": "PaymentMethodFuture"}
        }}));
        assert_eq!(
            d.get_easy_pay_provider(),
            Some(&EasyPayProvider::Unknown("NEWPAY".into()))
        );
    }

    #[test]
    fn card_and_virtual_account_methods_are_read() {
        let d = paid_with(
            json!({"method": {"type": "PaymentMethodCard", "card": {"brand": "LOCAL"}, "pointUsed": false}}),
        );
        assert!(
            matches!(d.get_method(), Some(PaymentMethod::Card(c)) if c.point_used == Some(false))
        );
        assert_eq!(d.get_easy_pay_provider(), None);

        let d = paid_with(json!({"method": {
            "type": "PaymentMethodVirtualAccount", "bank": "KDB", "accountNumber": "000",
            "expiredAt": "2024-02-01T00:00:00Z"
        }}));
        let Some(PaymentMethod::VirtualAccount(v)) = d.get_method() else {
            panic!("not virtual account")
        };
        assert_eq!(v.account_number.as_deref(), Some("000"));
        assert!(v.expired_at.is_some());
    }

    #[test]
    fn unknown_or_malformed_method_becomes_unknown() {
        for m in [json!({"type": "PaymentMethodFuture"}), json!({"foo": 1})] {
            let d = paid_with(json!({"method": m}));
            assert!(matches!(d.get_method(), Some(PaymentMethod::Unknown)));
        }
    }

    #[test]
    fn existing_response_without_new_fields_still_parses() {
        let d: PaymentDetailData = serde_json::from_value(base()).unwrap();
        assert!(d.get_method().is_none());
        assert!(d.get_channel().is_none());
        assert!(d.get_paid_at().is_none());
        assert!(d.get_custom_data().is_none());
        assert!(d.get_cancellations().is_empty());
        assert_eq!(d.get_cancelled_amount(), 0);
        assert_eq!(d.get_remaining_amount(), 1000);
    }

    #[test]
    fn channel_paid_at_and_custom_data_are_read() {
        let d = paid_with(json!({
            "channel": {"type": "TEST", "pgProvider": "NEW_PG", "pgMerchantId": "mid"},
            "paidAt": "2024-01-02T03:04:05Z",
            "customData": "{\"k\":1}"
        }));
        let ch = d.get_channel().unwrap();
        assert!(!ch.is_live());
        assert_eq!(
            d.get_paid_at().unwrap().to_rfc3339(),
            "2024-01-02T03:04:05+00:00"
        );
        assert_eq!(d.get_custom_data(), Some("{\"k\":1}"));
    }

    #[test]
    fn cancellations_and_cancelled_amounts_are_read() {
        let mut v = base();
        v["status"] = json!("PARTIAL_CANCELLED");
        v["amount"]["cancelled"] = json!(300);
        v["amount"]["cancelledTaxFree"] = json!(0);
        v["cancellations"] = json!([
            {"status": "SUCCEEDED", "id": "c1", "totalAmount": 300, "taxFreeAmount": 0, "vatAmount": 27,
             "reason": "r", "requestedAt": "2024-01-02T00:00:00Z", "cancelledAt": "2024-01-02T00:00:01Z",
             "trigger": "API"},
            {"status": "REQUESTED", "id": "c2", "totalAmount": 100, "taxFreeAmount": 0, "vatAmount": 9,
             "reason": "r", "requestedAt": "2024-01-03T00:00:00Z"},
            {"status": "BRAND_NEW", "id": "c3", "totalAmount": 1, "taxFreeAmount": 0, "vatAmount": 0,
             "reason": "r", "requestedAt": "2024-01-03T00:00:00Z"}
        ]);
        let d: PaymentDetailData = serde_json::from_value(v).unwrap();
        assert_eq!(d.get_cancelled_amount(), 300);
        assert_eq!(d.get_remaining_amount(), 700);
        let c = d.get_cancellations();
        assert_eq!(c.len(), 3);
        assert!(c[0].is_succeeded());
        assert!(!c[1].is_succeeded());
        assert_eq!(c[2].status, PaymentCancellationState::Unknown);
        assert!(!c[2].is_succeeded());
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

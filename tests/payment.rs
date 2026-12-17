//! 로컬 TCP 서버로 HTTP 를 모킹한다. 실제 PortOne API 는 호출하지 않는다.

mod common;

use portone::{
    PortOneAPI,
    errors::{Error, PortOneError},
    features::payment::{
        PortOnePaymentService, PreRegisterPaymentError,
        dto::{request::PreRegisterPaymentBody, response::PaymentStatus},
    },
};

use common::{KEY, mock_server};

async fn pre_register(status: &str, body: &str, key: Option<&str>) -> (Result<(), Error>, String) {
    let (url, handle) = mock_server(status, body).await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    let req = PreRegisterPaymentBody::new()
        .store_id("store-1")
        .total_amount(5000)
        .tax_free_amount(500)
        .currency("KRW");
    let result = api
        .pre_register_payment("order/1 a", &req, key)
        .await
        .map(|_| ());
    (result, handle.await.unwrap())
}

#[tokio::test]
async fn pre_register_builds_request() {
    let (r, raw) = pre_register("200 OK", "{}", Some(KEY)).await;
    r.unwrap();

    assert!(
        raw.starts_with("POST /payments/order%2F1%20a/pre-register HTTP/1.1"),
        "{raw}"
    );
    assert!(raw.contains("authorization: PortOne secret"));
    assert!(raw.contains(&format!("idempotency-key: \"{KEY}\"")));
    let json: serde_json::Value =
        serde_json::from_str(raw.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "storeId": "store-1",
            "totalAmount": 5000,
            "taxFreeAmount": 500,
            "currency": "KRW"
        })
    );
}

#[tokio::test]
async fn pre_register_without_key_or_fields_sends_empty_object() {
    let (url, handle) = mock_server("200 OK", "{}").await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    api.pre_register_payment("p1", &PreRegisterPaymentBody::new(), None)
        .await
        .unwrap();
    let raw = handle.await.unwrap();
    assert!(!raw.to_ascii_lowercase().contains("idempotency-key"));
    assert!(raw.ends_with("{}"), "{raw}");
}

#[tokio::test]
async fn pre_register_maps_already_paid() {
    let (r, _) = pre_register("409 Conflict", r#"{"type":"AlreadyPaidError"}"#, None).await;
    assert!(matches!(
        r.unwrap_err(),
        Error::PreRegisterPayment(PreRegisterPaymentError::AlreadyPaidError)
    ));
}

#[tokio::test]
async fn pre_register_keeps_other_409_unclassified() {
    let (r, _) = pre_register("409 Conflict", r#"{"type":"SomethingNew"}"#, None).await;
    assert!(matches!(
        r.unwrap_err(),
        Error::PortOneError(PortOneError::Unclassified { status: 409, .. })
    ));
    let (r, _) = pre_register(
        "409 Conflict",
        r#"{"type":"IDEMPOTENCY_OUTSTANDING_REQUEST"}"#,
        None,
    )
    .await;
    assert!(matches!(
        r.unwrap_err(),
        Error::PortOneError(PortOneError::IdempotencyOutstandingRequestError)
    ));
}

#[tokio::test]
async fn pre_register_maps_auth_and_validation_errors() {
    let cases = [
        ("401 Unauthorized", r#"{"type":"UnauthorizedError"}"#),
        ("403 Forbidden", r#"{"type":"ForbiddenError"}"#),
        ("400 Bad Request", r#"{"type":"InvalidRequestError"}"#),
    ];
    for (status, body) in cases {
        let (r, _) = pre_register(status, body, None).await;
        let ok = matches!(
            (status, r.unwrap_err()),
            (
                "401 Unauthorized",
                Error::PortOneError(PortOneError::UnauthorizedError)
            ) | (
                "403 Forbidden",
                Error::PortOneError(PortOneError::ForbiddenError)
            ) | (
                "400 Bad Request",
                Error::PortOneError(PortOneError::InvalidRequestError)
            )
        );
        assert!(ok, "{status}");
    }
}

#[tokio::test]
async fn pre_register_rejects_bad_idempotency_key_without_request() {
    let api = PortOneAPI::new()
        .authed_api("secret")
        .with_base_url("http://127.0.0.1:1");
    let r = api
        .pre_register_payment("p1", &PreRegisterPaymentBody::new(), Some("short"))
        .await;
    assert!(matches!(
        r.unwrap_err(),
        Error::PortOneError(PortOneError::InvalidRequestError)
    ));
}

#[tokio::test]
async fn get_payment_detail_keeps_non_paid_payment_with_method_details() {
    let body = r#"{"id":"p1","status":"VIRTUAL_ACCOUNT_ISSUED","transactionId":"t","merchantId":"m","storeId":"s","orderName":"o","requestedAt":"2026-01-01T00:00:00Z","updatedAt":"2026-01-01T00:00:00Z","amount":{"total":1000,"taxFree":0,"discount":0,"paid":0},"currency":"KRW","customer":{},"method":{"type":"PaymentMethodVirtualAccount","accountNumber":"000"}}"#;
    let (url, handle) = mock_server("200 OK", body).await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    let data = api
        .get_payment_detail("p1")
        .await
        .unwrap()
        .get_data()
        .expect("payment must not look absent");
    handle.await.unwrap();
    assert_eq!(data.get_status(), &PaymentStatus::VirtualAccountIssued);
    assert!(!data.check_status());
    assert!(data.get_method().is_some());
}

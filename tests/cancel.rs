//! 로컬 TCP 서버로 HTTP 를 모킹한다. 실제 PortOne API 는 호출하지 않는다.

use portone::{
    PortOneAPI,
    errors::{Error, PortOneError},
    features::cancel::CancelError,
    features::cancel::{
        PortOneCancelService,
        dto::{CancelPaymentBody, CancelRefundAccount, CancelRequester, PaymentCancellationStatus},
    },
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

const KEY: &str = "0123456789abcdef0123";

const SUCCESS: &str = r#"{"cancellation":{"status":"SUCCEEDED","id":"c-1","pgCancellationId":"pg-1","totalAmount":3000,"taxFreeAmount":0,"vatAmount":273,"reason":"test","cancelledAt":"2026-01-01T00:00:00Z","requestedAt":"2026-01-01T00:00:00Z","receiptUrl":"https://example.com/r","trigger":"API"}}"#;

/// 요청 하나를 받아 원문을 돌려주고 지정한 응답을 보내는 서버를 띄운다.
async fn mock_server(status: &str, body: &str) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );

    let handle = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 1024];
        loop {
            let n = sock.read(&mut chunk).await.unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).to_string();
            if let Some(pos) = text.find("\r\n\r\n") {
                let len = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if buf.len() >= pos + 4 + len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        sock.write_all(response.as_bytes()).await.unwrap();
        sock.shutdown().await.ok();
        String::from_utf8_lossy(&buf).to_string()
    });

    (url, handle)
}

async fn cancel_with(
    status: &str,
    body: &str,
    key: Option<&str>,
) -> (
    Result<
        portone::types::PortOneResponse<portone::features::cancel::dto::CancelPaymentResponse>,
        Error,
    >,
    String,
) {
    let (url, handle) = mock_server(status, body).await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    let req = CancelPaymentBody::new("test").amount(3000);
    let result = api.cancel_payment("pay/1 a", &req, key).await;
    (result, handle.await.unwrap())
}

fn port_one_error(r: Result<impl std::fmt::Debug, Error>) -> PortOneError {
    match r.unwrap_err() {
        Error::PortOneError(e) => e,
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn partial_cancel_builds_request_and_parses_response() {
    let (url, handle) = mock_server("200 OK", SUCCESS).await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    let body = CancelPaymentBody::new("test")
        .amount(3000)
        .current_cancellable_amount(9000)
        .requester(CancelRequester::Admin)
        .skip_webhook(true)
        .refund_account(CancelRefundAccount {
            bank: "KDB".into(),
            number: "123".into(),
            holder_name: "name".into(),
            holder_phone_number: None,
        });

    let res = api
        .cancel_payment("pay/1 a", &body, Some(KEY))
        .await
        .unwrap()
        .get_data()
        .unwrap();
    let raw = handle.await.unwrap();

    assert!(
        raw.starts_with("POST /payments/pay%2F1%20a/cancel HTTP/1.1"),
        "{raw}"
    );
    assert!(raw.contains("authorization: PortOne secret"));
    assert!(raw.contains(&format!("idempotency-key: \"{KEY}\"")));
    let json: serde_json::Value =
        serde_json::from_str(raw.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "reason": "test",
            "amount": 3000,
            "currentCancellableAmount": 9000,
            "requester": "ADMIN",
            "skipWebhook": true,
            "refundAccount": {"bank": "KDB", "number": "123", "holderName": "name"}
        })
    );

    let c = res.get_cancellation();
    assert!(c.is_succeeded());
    assert_eq!(c.get_status(), PaymentCancellationStatus::Succeeded);
    assert_eq!(c.get_total_amount(), 3000);
    assert_eq!(c.get_vat_amount(), 273);
    assert_eq!(c.get_receipt_url(), Some("https://example.com/r"));
    assert_eq!(c.get_trigger(), Some("API"));
}

#[tokio::test]
async fn unknown_or_requested_status_is_not_success() {
    for (raw, want) in [
        ("REQUESTED", PaymentCancellationStatus::Requested),
        ("BRAND_NEW", PaymentCancellationStatus::Unknown),
    ] {
        let body = SUCCESS.replace("SUCCEEDED", raw);
        let (r, _) = cancel_with("200 OK", &body, None).await;
        let c = r.unwrap().get_data().unwrap().into_cancellation();
        assert_eq!(c.get_status(), want);
        assert!(!c.is_succeeded(), "{raw}");
    }
}

#[tokio::test]
async fn current_cancellable_amount_mismatch_is_consistency_error() {
    let (url, handle) = mock_server(
        "409 Conflict",
        r#"{"type":"CancellableAmountConsistencyBrokenError","message":"m"}"#,
    )
    .await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    // 같은 부분 취소를 이미 처리한 뒤 오래된 잔액(9000)으로 다시 요청한 상황
    let body = CancelPaymentBody::new("test")
        .amount(3000)
        .current_cancellable_amount(9000);
    let err = api
        .cancel_payment("pay-1", &body, Some(KEY))
        .await
        .unwrap_err();
    let raw = handle.await.unwrap();
    assert!(raw.contains(r#""currentCancellableAmount":9000"#), "{raw}");
    assert!(matches!(
        err,
        Error::Cancel(CancelError::CancellableAmountConsistencyBrokenError)
    ));
}

#[tokio::test]
async fn retry_with_same_key_sends_identical_request() {
    let (first, a) = cancel_with("200 OK", SUCCESS, Some(KEY)).await;
    let (second, b) = cancel_with("200 OK", SUCCESS, Some(KEY)).await;
    assert!(first.is_ok() && second.is_ok());
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let key_line = |raw: &str| {
        raw.lines()
            .find(|l| l.starts_with("idempotency-key:"))
            .map(str::to_owned)
    };
    assert!(key_line(&a).is_some());
    assert_eq!(key_line(&a), key_line(&b));
    assert_eq!(a.split("\r\n\r\n").nth(1), b.split("\r\n\r\n").nth(1));
}

#[tokio::test]
async fn full_cancel_omits_amount() {
    let (url, handle) = mock_server("200 OK", SUCCESS).await;
    let api = PortOneAPI::new().authed_api("secret").with_base_url(&url);
    api.cancel_payment("p1", &CancelPaymentBody::new("full"), None)
        .await
        .unwrap();
    let raw = handle.await.unwrap();
    assert!(!raw.to_ascii_lowercase().contains("idempotency-key"));
    assert!(raw.ends_with(r#"{"reason":"full"}"#), "{raw}");
}

#[tokio::test]
async fn invalid_idempotency_key_is_rejected_without_request() {
    let api = PortOneAPI::new()
        .authed_api("secret")
        .with_base_url("http://127.0.0.1:1");
    let r = api
        .cancel_payment("p1", &CancelPaymentBody::new("x"), Some("short"))
        .await;
    assert!(matches!(
        port_one_error(r),
        PortOneError::InvalidRequestError
    ));
}

#[tokio::test]
async fn maps_conflict_errors_by_type() {
    let cases = [
        ("PaymentAlreadyCancelledError", "already"),
        ("CancelAmountExceedsCancellableAmountError", "exceeds"),
        ("CancellableAmountConsistencyBrokenError", "consistency"),
        ("PaymentNotPaidError", "notpaid"),
        ("MaxCancelCountReachedError", "maxcount"),
        ("IDEMPOTENCY_OUTSTANDING_REQUEST", "outstanding"),
    ];
    for (ty, tag) in cases {
        let body = format!(r#"{{"type":"{ty}","message":"m"}}"#);
        let (r, _) = cancel_with("409 Conflict", &body, None).await;
        let e = r.unwrap_err();
        let ok = match tag {
            "already" => matches!(e, Error::Cancel(CancelError::PaymentAlreadyCancelledError)),
            "exceeds" => matches!(
                e,
                Error::Cancel(CancelError::CancelAmountExceedsCancellableAmountError)
            ),
            "consistency" => matches!(
                e,
                Error::Cancel(CancelError::CancellableAmountConsistencyBrokenError)
            ),
            "notpaid" => matches!(e, Error::Cancel(CancelError::PaymentNotPaidError)),
            "maxcount" => matches!(e, Error::Cancel(CancelError::MaxCancelCountReachedError)),
            _ => matches!(
                e,
                Error::PortOneError(PortOneError::IdempotencyOutstandingRequestError)
            ),
        };
        assert!(ok, "{ty} -> {e:?}");
    }
}

#[tokio::test]
async fn maps_not_found_auth_and_pg_errors() {
    let (r, _) = cancel_with("404 Not Found", r#"{"type":"PaymentNotFoundError"}"#, None).await;
    assert!(matches!(
        port_one_error(r),
        PortOneError::PaymentNotFoundError
    ));

    let (r, _) = cancel_with("401 Unauthorized", r#"{"type":"UnauthorizedError"}"#, None).await;
    assert!(matches!(port_one_error(r), PortOneError::UnauthorizedError));

    let (r, _) = cancel_with("403 Forbidden", r#"{"type":"ForbiddenError"}"#, None).await;
    assert!(matches!(port_one_error(r), PortOneError::ForbiddenError));

    let body = r#"{"type":"PgProviderError","message":"m","pgCode":"E1","pgMessage":"denied"}"#;
    let (r, _) = cancel_with("502 Bad Gateway", body, None).await;
    match port_one_error(r) {
        PortOneError::PgProviderError { code, message } => {
            assert_eq!(code.as_deref(), Some("E1"));
            assert_eq!(message.as_deref(), Some("denied"));
        }
        e => panic!("{e:?}"),
    }
}

#[tokio::test]
async fn falls_back_to_status_when_body_is_not_typed() {
    let (r, _) = cancel_with("404 Not Found", "not json", None).await;
    assert!(matches!(
        port_one_error(r),
        PortOneError::PaymentNotFoundError
    ));
    let (r, _) = cancel_with("409 Conflict", r#"{"type":"Other"}"#, None).await;
    assert!(matches!(
        port_one_error(r),
        PortOneError::Unclassified { status: 409, .. }
    ));
}

/// 실제 REST API 형태(SCREAMING_SNAKE `type`)의 본문.
#[tokio::test]
async fn screaming_snake_types_are_classified() {
    let cases = [
        (
            "404 Not Found",
            r#"{"type":"PAYMENT_NOT_FOUND","message":"m"}"#,
        ),
        (
            "401 Unauthorized",
            r#"{"type":"UNAUTHORIZED","message":"m"}"#,
        ),
        ("403 Forbidden", r#"{"type":"FORBIDDEN","message":"m"}"#),
        (
            "400 Bad Request",
            r#"{"type":"INVALID_REQUEST","message":"m"}"#,
        ),
    ];
    for (status, body) in cases {
        let (r, _) = cancel_with(status, body, None).await;
        assert!(!matches!(
            port_one_error(r),
            PortOneError::Unclassified { .. } | PortOneError::UnknownError
        ));
    }
}

#[tokio::test]
async fn pg_provider_error_in_api_spelling_keeps_pg_code_and_message() {
    let body = r#"{"type":"PG_PROVIDER","message":"PG사에서 오류가 발생했습니다.","pgCode":"500626","pgMessage":"기 취소 거래"}"#;
    let (r, _) = cancel_with("502 Bad Gateway", body, None).await;
    let err = r.unwrap_err();
    assert!(err.is_already_cancelled());
    match err {
        Error::PortOneError(PortOneError::PgProviderError { code, message }) => {
            assert_eq!(code.as_deref(), Some("500626"));
            assert_eq!(message.as_deref(), Some("기 취소 거래"));
        }
        e => panic!("{e:?}"),
    }
}

#[tokio::test]
async fn already_cancelled_in_both_spellings() {
    for ty in ["PAYMENT_ALREADY_CANCELLED", "PaymentAlreadyCancelledError"] {
        let body = format!(r#"{{"type":"{ty}","message":"이미 취소된 결제입니다."}}"#);
        let (r, _) = cancel_with("409 Conflict", &body, None).await;
        let err = r.unwrap_err();
        assert!(matches!(
            err,
            Error::Cancel(CancelError::PaymentAlreadyCancelledError)
        ));
        assert!(err.is_already_cancelled());
    }
}

#[tokio::test]
async fn other_pg_errors_are_not_already_cancelled() {
    let body = r#"{"type":"PG_PROVIDER","message":"m","pgCode":"E1","pgMessage":"denied"}"#;
    let (r, _) = cancel_with("502 Bad Gateway", body, None).await;
    assert!(!r.unwrap_err().is_already_cancelled());

    let pg_by_message = PortOneError::PgProviderError {
        code: None,
        message: Some("기 취소 거래".into()),
    };
    assert!(pg_by_message.is_pg_already_cancelled());
    assert!(!PortOneError::UnknownError.is_pg_already_cancelled());
}

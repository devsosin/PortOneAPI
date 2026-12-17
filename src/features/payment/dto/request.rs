use serde::{Deserialize, Serialize};

/// `POST /payments/{paymentId}/pre-register` 요청 본문. 모든 필드는 선택이다.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreRegisterPaymentBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tax_free_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
}

impl PreRegisterPaymentBody {
    pub fn new() -> Self {
        Self::default()
    }

    /// 접근 권한이 있는 상점 아이디. 생략하면 인증 정보의 상점을 쓴다.
    pub fn store_id(mut self, store_id: impl Into<String>) -> Self {
        self.store_id = Some(store_id.into());
        self
    }

    /// 결제 총 금액.
    pub fn total_amount(mut self, amount: i64) -> Self {
        self.total_amount = Some(amount);
        self
    }

    /// 결제 면세 금액.
    pub fn tax_free_amount(mut self, amount: i64) -> Self {
        self.tax_free_amount = Some(amount);
        self
    }

    /// 통화 코드 (예: `KRW`). 문서의 Currency 열거값을 그대로 사용한다.
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }
}

/// 사전 등록 성공 응답 (문서상 필드 없는 객체).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PreRegisterPaymentResponse {}

pub mod dto;
mod errors;

use crate::{
    AuthedPortOneAPI,
    features::payment::dto::{
        request::{PreRegisterPaymentBody, PreRegisterPaymentResponse},
        response::PaymentDetailData,
    },
    types::{ClientResult, PortOneResponse},
};

pub use errors::PreRegisterPaymentError;

pub trait PortOnePaymentService: Send + Sync {
    fn get_payment_detail(
        &self,
        payment_id: &str,
    ) -> impl Future<Output = ClientResult<PortOneResponse<PaymentDetailData>>> + Send;

    /// 결제 정보를 사전 등록한다(`POST /payments/{paymentId}/pre-register`).
    ///
    /// 이미 결제가 끝난 건은 `Error::PreRegisterPayment(AlreadyPaidError)`.
    /// `idempotency_key` 를 주면 `Idempotency-Key` 헤더로 보내 재시도 시 중복 처리를 막는다
    /// (16~256자 ASCII).
    fn pre_register_payment(
        &self,
        payment_id: &str,
        body: &PreRegisterPaymentBody,
        idempotency_key: Option<&str>,
    ) -> impl Future<Output = ClientResult<PortOneResponse<PreRegisterPaymentResponse>>> + Send;
}

impl PortOnePaymentService for AuthedPortOneAPI {
    async fn get_payment_detail(
        &self,
        payment_id: &str,
    ) -> ClientResult<PortOneResponse<PaymentDetailData>> {
        let url = self.build_url(&["payments", payment_id], &[])?;
        self.request::<(), _>(reqwest::Method::GET, url, None, None)
            .await
    }

    async fn pre_register_payment(
        &self,
        payment_id: &str,
        body: &PreRegisterPaymentBody,
        idempotency_key: Option<&str>,
    ) -> ClientResult<PortOneResponse<PreRegisterPaymentResponse>> {
        self.send_post(
            &["payments", payment_id, "pre-register"],
            body,
            idempotency_key,
        )
        .await
        .map_err(PreRegisterPaymentError::refine)
    }
}

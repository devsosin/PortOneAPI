//! 결제수단 응답 타입 (`docs/rest-v2/payment/payment.md` 의 `PaymentMethod` 계열).
//!
//! 문서에 없는 `type`·값은 `Unknown` 으로 받는다(응답 전체를 버리지 않고, 성공으로 취급하지도 않는다).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};

/// 간편결제사 (`docs/rest-v2/00-basics/schemas-common.md#easypayprovider`).
/// 문서에 없는 값은 원문을 담은 `Unknown`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EasyPayProvider {
    Samsungpay,
    Kakaopay,
    Naverpay,
    Payco,
    Ssgpay,
    Chai,
    Lpay,
    Kpay,
    Tosspay,
    Lgpay,
    Pinpay,
    Applepay,
    Skpay,
    TossBrandpay,
    KbApp,
    Alipay,
    Hyphen,
    Tmoney,
    Paypal,
    Smilepay,
    Mir,
    Wechat,
    Linepay,
    Klarna,
    Grabpay,
    Shopeepay,
    Jkopay,
    Paypay,
    Amazonpay,
    Rakutenpay,
    Dbarai,
    Aupay,
    Merpay,
    Moneytree,
    Kplus,
    Tinaba,
    BillEase,
    Kredivo,
    RabbitLinePay,
    AlipayHk,
    AkulakuPayLater,
    Boost,
    Bpi,
    Dana,
    GCash,
    Hipay,
    Mpay,
    TouchNGo,
    TrueMoney,
    DokuWallet,
    JeniusPay,
    Ovo,
    Maya,
    Qris,
    ThaiQr,
    GooglePay,
    RocketPay,
    Unknown(String),
}

impl EasyPayProvider {
    pub fn from_api(value: &str) -> Self {
        match value {
            "SAMSUNGPAY" => Self::Samsungpay,
            "KAKAOPAY" => Self::Kakaopay,
            "NAVERPAY" => Self::Naverpay,
            "PAYCO" => Self::Payco,
            "SSGPAY" => Self::Ssgpay,
            "CHAI" => Self::Chai,
            "LPAY" => Self::Lpay,
            "KPAY" => Self::Kpay,
            "TOSSPAY" => Self::Tosspay,
            "LGPAY" => Self::Lgpay,
            "PINPAY" => Self::Pinpay,
            "APPLEPAY" => Self::Applepay,
            "SKPAY" => Self::Skpay,
            "TOSS_BRANDPAY" => Self::TossBrandpay,
            "KB_APP" => Self::KbApp,
            "ALIPAY" => Self::Alipay,
            "HYPHEN" => Self::Hyphen,
            "TMONEY" => Self::Tmoney,
            "PAYPAL" => Self::Paypal,
            "SMILEPAY" => Self::Smilepay,
            "MIR" => Self::Mir,
            "WECHAT" => Self::Wechat,
            "LINEPAY" => Self::Linepay,
            "KLARNA" => Self::Klarna,
            "GRABPAY" => Self::Grabpay,
            "SHOPEEPAY" => Self::Shopeepay,
            "JKOPAY" => Self::Jkopay,
            "PAYPAY" => Self::Paypay,
            "AMAZONPAY" => Self::Amazonpay,
            "RAKUTENPAY" => Self::Rakutenpay,
            "DBARAI" => Self::Dbarai,
            "AUPAY" => Self::Aupay,
            "MERPAY" => Self::Merpay,
            "MONEYTREE" => Self::Moneytree,
            "KPLUS" => Self::Kplus,
            "TINABA" => Self::Tinaba,
            "BILL_EASE" => Self::BillEase,
            "KREDIVO" => Self::Kredivo,
            "RABBIT_LINE_PAY" => Self::RabbitLinePay,
            "ALIPAY_HK" => Self::AlipayHk,
            "AKULAKU_PAY_LATER" => Self::AkulakuPayLater,
            "BOOST" => Self::Boost,
            "BPI" => Self::Bpi,
            "DANA" => Self::Dana,
            "G_CASH" => Self::GCash,
            "HIPAY" => Self::Hipay,
            "MPAY" => Self::Mpay,
            "TOUCH_N_GO" => Self::TouchNGo,
            "TRUE_MONEY" => Self::TrueMoney,
            "DOKU_WALLET" => Self::DokuWallet,
            "JENIUS_PAY" => Self::JeniusPay,
            "OVO" => Self::Ovo,
            "MAYA" => Self::Maya,
            "QRIS" => Self::Qris,
            "THAI_QR" => Self::ThaiQr,
            "GOOGLE_PAY" => Self::GooglePay,
            "ROCKET_PAY" => Self::RocketPay,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl<'de> Deserialize<'de> for EasyPayProvider {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from_api(&raw))
    }
}

/// 카드 상세 정보 (`Card`). 코드 값은 원문 문자열로 둔다.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub publisher: Option<String>,
    pub issuer: Option<String>,
    pub brand: Option<String>,
    #[serde(rename = "type")]
    pub card_type: Option<String>,
    pub owner_type: Option<String>,
    pub bin: Option<String>,
    pub name: Option<String>,
    /// 마스킹된 카드 번호
    pub number: Option<String>,
}

/// 카드 결제수단 (`PaymentMethodCard`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethodCard {
    pub card: Option<Card>,
    pub approval_number: Option<String>,
    pub point_used: Option<bool>,
}

/// 계좌이체 (`PaymentMethodTransfer`). `bank` 는 표준 은행 코드 원문.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethodTransfer {
    pub bank: Option<String>,
    pub account_number: Option<String>,
}

/// 가상계좌 (`PaymentMethodVirtualAccount`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethodVirtualAccount {
    pub bank: Option<String>,
    pub account_number: Option<String>,
    pub account_type: Option<String>,
    pub remittee_name: Option<String>,
    pub remitter_name: Option<String>,
    pub expired_at: Option<DateTime<Utc>>,
    pub issued_at: Option<DateTime<Utc>>,
    pub refund_status: Option<String>,
}

/// 간편결제 수단 (`PaymentMethodEasyPayMethod`).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum EasyPayMethod {
    #[serde(rename = "PaymentMethodCard")]
    Card(PaymentMethodCard),
    #[serde(rename = "PaymentMethodEasyPayMethodCharge")]
    Charge { bank: Option<String> },
    #[serde(rename = "PaymentMethodTransfer")]
    Transfer(PaymentMethodTransfer),
    #[serde(other)]
    Unknown,
}

/// 간편결제 (`PaymentMethodEasyPay`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethodEasyPay {
    pub provider: Option<EasyPayProvider>,
    pub easy_pay_method: Option<EasyPayMethod>,
}

/// 결제수단 (`PaymentMethod`, `type` 으로 구분). 알 수 없는 `type` 은 `Unknown`.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PaymentMethod {
    #[serde(rename = "PaymentMethodCard")]
    Card(PaymentMethodCard),
    #[serde(rename = "PaymentMethodConvenienceStore")]
    ConvenienceStore,
    #[serde(rename = "PaymentMethodCrypto")]
    Crypto,
    #[serde(rename = "PaymentMethodEasyPay")]
    EasyPay(PaymentMethodEasyPay),
    #[serde(rename = "PaymentMethodGiftCertificate")]
    GiftCertificate,
    #[serde(rename = "PaymentMethodMobile")]
    Mobile,
    #[serde(rename = "PaymentMethodTransfer")]
    Transfer(PaymentMethodTransfer),
    #[serde(rename = "PaymentMethodVirtualAccount")]
    VirtualAccount(PaymentMethodVirtualAccount),
    #[serde(other)]
    Unknown,
}

impl PaymentMethod {
    /// 간편결제일 때 결제사.
    pub fn easy_pay_provider(&self) -> Option<&EasyPayProvider> {
        match self {
            Self::EasyPay(e) => e.provider.as_ref(),
            _ => None,
        }
    }
}

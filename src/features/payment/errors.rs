use thiserror::Error;

use crate::errors::{Error, PortOneError, type_key};

/// Rejections that only the pre-register endpoint returns (`PreRegisterPaymentError`).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PreRegisterPaymentError {
    #[error("Payment Already Paid")]
    AlreadyPaidError, // 409
}

impl PreRegisterPaymentError {
    /// Maps the `type` of an error response; `None` for types the endpoint does not define.
    pub fn from_type(kind: &str) -> Option<Self> {
        // Arms are `type_key` forms: the API sends `PAYMENT_NOT_FOUND`, the docs name it `PaymentNotFoundError`.
        Some(match type_key(kind).as_str() {
            "ALREADYPAID" => Self::AlreadyPaidError,
            _ => return None,
        })
    }

    /// Replaces a generic unclassified response error with the endpoint specific one, if any.
    pub(super) fn refine(err: Error) -> Error {
        match err {
            Error::PortOneError(PortOneError::Unclassified { status, kind }) => {
                match Self::from_type(&kind) {
                    Some(specific) => specific.into(),
                    None => PortOneError::Unclassified { status, kind }.into(),
                }
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_maps_known_types_only() {
        let known = PortOneError::Unclassified {
            status: 409,
            kind: "AlreadyPaidError".into(),
        };
        assert!(matches!(
            PreRegisterPaymentError::refine(known.into()),
            Error::PreRegisterPayment(PreRegisterPaymentError::AlreadyPaidError)
        ));

        let unknown = PortOneError::Unclassified {
            status: 409,
            kind: "SomethingNew".into(),
        };
        assert!(matches!(
            PreRegisterPaymentError::refine(unknown.into()),
            Error::PortOneError(PortOneError::Unclassified { .. })
        ));
    }
}

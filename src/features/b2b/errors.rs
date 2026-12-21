use thiserror::Error;

use crate::errors::{Error, PortOneError, type_key};

/// Rejections that only the B2B endpoints (tax invoice, counterparty) return.
///
/// Every variant is a response `type` named in `docs/rest-v2/cash-receipt-tax-invoice/`; the
/// comment on a variant is the status code the docs list for it. Shared rejections
/// (`InvalidRequestError`, `UnauthorizedError`, `ForbiddenError`) stay in [`PortOneError`]; a
/// `type` that is not listed here stays [`PortOneError::Unclassified`], so match with a `_` arm.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum B2bError {
    #[error("B2B not enabled")]
    B2bNotEnabledError, // 403

    #[error("B2B external service")]
    B2bExternalServiceError, // 502

    #[error("B2B supplier not found")]
    B2bSupplierNotFoundError, // 404

    #[error("B2B recipient not found")]
    B2bRecipientNotFoundError, // 404

    #[error("B2B counterparty not found")]
    B2bCounterpartyNotFoundError, // 404

    #[error("B2B original tax invoice not found")]
    B2bOriginalTaxInvoiceNotFoundError, // 404

    #[error("B2B tax invoice not found")]
    B2bTaxInvoiceNotFoundError, // 404

    #[error("B2B bulk tax invoice not found")]
    B2bBulkTaxInvoiceNotFoundError, // 404

    #[error("B2B tax invoice attachment not found")]
    B2bTaxInvoiceAttachmentNotFoundError, // 404

    #[error("B2B file not found")]
    B2bFileNotFoundError, // 404

    #[error("B2B certificate unregistered")]
    B2bCertificateUnregisteredError, // 404

    #[error("B2B counterparty verification not found")]
    B2bCounterpartyVerificationNotFoundError, // 404

    #[error("B2B id already exists")]
    B2bIdAlreadyExistsError, // 409

    #[error("B2B tax invoice supplier document key already used")]
    B2bTaxInvoiceSupplierDocumentKeyAlreadyUsedError, // 400

    #[error("B2B tax invoice recipient document key already used")]
    B2bTaxInvoiceRecipientDocumentKeyAlreadyUsedError, // 400

    #[error("B2B tax invoice no supplier document key")]
    B2bTaxInvoiceNoSupplierDocumentKeyError, // 400

    #[error("B2B tax invoice no recipient document key")]
    B2bTaxInvoiceNoRecipientDocumentKeyError, // 400

    #[error("B2B document key cannot be changed")]
    B2bDocumentKeyCannotBeChangedError, // 400

    #[error("B2B modification not provided")]
    B2bModificationNotProvidedError, // 400

    #[error("B2B cannot change tax type")]
    B2BCannotChangeTaxTypeError, // 400

    #[error("B2B tax invoice status not sending completed")]
    B2BTaxInvoiceStatusNotSendingCompletedError, // 400

    #[error("B2B issuance type mismatch")]
    B2bIssuanceTypeMismatchError, // 400

    #[error("B2B tax invoice not issued status")]
    B2bTaxInvoiceNotIssuedStatusError, // 400

    #[error("B2B tax invoice not drafted status")]
    B2bTaxInvoiceNotDraftedStatusError, // 400

    #[error("B2B tax invoice not requested status")]
    B2bTaxInvoiceNotRequestedStatusError, // 400

    #[error("B2B tax invoice non deletable status")]
    B2bTaxInvoiceNonDeletableStatusError, // 400

    #[error("B2B counterparty nts not connected")]
    B2bCounterpartyNtsNotConnectedError, // 400

    #[error("B2B counterparty nts connection failed")]
    B2bCounterpartyNtsConnectionFailedError, // 502

    #[error("B2B counterparty brn invalid")]
    B2bCounterpartyBrnInvalidError, // 400

    #[error("B2B counterparty brn modification not allowed")]
    B2bCounterpartyBrnModificationNotAllowedError, // 400

    #[error("B2B counterparty self origin brn mismatch")]
    B2bCounterpartySelfOriginBrnMismatchError, // 400

    #[error("B2B counterparty too many additional contacts")]
    B2bCounterpartyTooManyAdditionalContactsError, // 400

    #[error("B2B counterparty missing required fields")]
    B2bCounterpartyMissingRequiredFieldsError, // 400

    #[error("B2B counterparty verification brn mismatch")]
    B2bCounterpartyVerificationBrnMismatchError, // 400

    #[error("B2B counterparty verification type mismatch")]
    B2bCounterpartyVerificationTypeMismatchError, // 400

    #[error("B2B counterparty verification invalid")]
    B2bCounterpartyVerificationInvalidError, // 400

    #[error("B2B counterparty partner not connectable")]
    B2bCounterpartyPartnerNotConnectableError, // 403

    #[error("B2B counterparty partner not deletable")]
    B2bCounterpartyPartnerNotDeletableError, // 403

    #[error("B2B counterparty partner not updatable")]
    B2bCounterpartyPartnerNotUpdatableError, // 403

    #[error("B2B counterparty ongoing tax invoice exists")]
    B2bCounterpartyOngoingTaxInvoiceExistsError, // 409

    #[error("B2B counterparty id already exists")]
    B2bCounterpartyIdAlreadyExistsError, // 409

    #[error("B2B counterparty id already exists by partner")]
    B2bCounterpartyIdAlreadyExistsByPartnerError, // 409
}

impl B2bError {
    /// Maps the `type` of an error response; `None` for types the B2B endpoints do not define.
    pub fn from_type(kind: &str) -> Option<Self> {
        // Arms are `type_key` forms: the API sends `PAYMENT_NOT_FOUND`, the docs name it `PaymentNotFoundError`.
        Some(match type_key(kind).as_str() {
            "B2BNOTENABLED" => Self::B2bNotEnabledError,
            "B2BEXTERNALSERVICE" => Self::B2bExternalServiceError,
            "B2BSUPPLIERNOTFOUND" => Self::B2bSupplierNotFoundError,
            "B2BRECIPIENTNOTFOUND" => Self::B2bRecipientNotFoundError,
            "B2BCOUNTERPARTYNOTFOUND" => Self::B2bCounterpartyNotFoundError,
            "B2BORIGINALTAXINVOICENOTFOUND" => Self::B2bOriginalTaxInvoiceNotFoundError,
            "B2BTAXINVOICENOTFOUND" => Self::B2bTaxInvoiceNotFoundError,
            "B2BBULKTAXINVOICENOTFOUND" => Self::B2bBulkTaxInvoiceNotFoundError,
            "B2BTAXINVOICEATTACHMENTNOTFOUND" => Self::B2bTaxInvoiceAttachmentNotFoundError,
            "B2BFILENOTFOUND" => Self::B2bFileNotFoundError,
            "B2BCERTIFICATEUNREGISTERED" => Self::B2bCertificateUnregisteredError,
            "B2BCOUNTERPARTYVERIFICATIONNOTFOUND" => Self::B2bCounterpartyVerificationNotFoundError,
            "B2BIDALREADYEXISTS" => Self::B2bIdAlreadyExistsError,
            "B2BTAXINVOICESUPPLIERDOCUMENTKEYALREADYUSED" => {
                Self::B2bTaxInvoiceSupplierDocumentKeyAlreadyUsedError
            }
            "B2BTAXINVOICERECIPIENTDOCUMENTKEYALREADYUSED" => {
                Self::B2bTaxInvoiceRecipientDocumentKeyAlreadyUsedError
            }
            "B2BTAXINVOICENOSUPPLIERDOCUMENTKEY" => Self::B2bTaxInvoiceNoSupplierDocumentKeyError,
            "B2BTAXINVOICENORECIPIENTDOCUMENTKEY" => Self::B2bTaxInvoiceNoRecipientDocumentKeyError,
            "B2BDOCUMENTKEYCANNOTBECHANGED" => Self::B2bDocumentKeyCannotBeChangedError,
            "B2BMODIFICATIONNOTPROVIDED" => Self::B2bModificationNotProvidedError,
            "B2BCANNOTCHANGETAXTYPE" => Self::B2BCannotChangeTaxTypeError,
            "B2BTAXINVOICESTATUSNOTSENDINGCOMPLETED" => {
                Self::B2BTaxInvoiceStatusNotSendingCompletedError
            }
            "B2BISSUANCETYPEMISMATCH" => Self::B2bIssuanceTypeMismatchError,
            "B2BTAXINVOICENOTISSUEDSTATUS" => Self::B2bTaxInvoiceNotIssuedStatusError,
            "B2BTAXINVOICENOTDRAFTEDSTATUS" => Self::B2bTaxInvoiceNotDraftedStatusError,
            "B2BTAXINVOICENOTREQUESTEDSTATUS" => Self::B2bTaxInvoiceNotRequestedStatusError,
            "B2BTAXINVOICENONDELETABLESTATUS" => Self::B2bTaxInvoiceNonDeletableStatusError,
            "B2BCOUNTERPARTYNTSNOTCONNECTED" => Self::B2bCounterpartyNtsNotConnectedError,
            "B2BCOUNTERPARTYNTSCONNECTIONFAILED" => Self::B2bCounterpartyNtsConnectionFailedError,
            "B2BCOUNTERPARTYBRNINVALID" => Self::B2bCounterpartyBrnInvalidError,
            "B2BCOUNTERPARTYBRNMODIFICATIONNOTALLOWED" => {
                Self::B2bCounterpartyBrnModificationNotAllowedError
            }
            "B2BCOUNTERPARTYSELFORIGINBRNMISMATCH" => {
                Self::B2bCounterpartySelfOriginBrnMismatchError
            }
            "B2BCOUNTERPARTYTOOMANYADDITIONALCONTACTS" => {
                Self::B2bCounterpartyTooManyAdditionalContactsError
            }
            "B2BCOUNTERPARTYMISSINGREQUIREDFIELDS" => {
                Self::B2bCounterpartyMissingRequiredFieldsError
            }
            "B2BCOUNTERPARTYVERIFICATIONBRNMISMATCH" => {
                Self::B2bCounterpartyVerificationBrnMismatchError
            }
            "B2BCOUNTERPARTYVERIFICATIONTYPEMISMATCH" => {
                Self::B2bCounterpartyVerificationTypeMismatchError
            }
            "B2BCOUNTERPARTYVERIFICATIONINVALID" => Self::B2bCounterpartyVerificationInvalidError,
            "B2BCOUNTERPARTYPARTNERNOTCONNECTABLE" => {
                Self::B2bCounterpartyPartnerNotConnectableError
            }
            "B2BCOUNTERPARTYPARTNERNOTDELETABLE" => Self::B2bCounterpartyPartnerNotDeletableError,
            "B2BCOUNTERPARTYPARTNERNOTUPDATABLE" => Self::B2bCounterpartyPartnerNotUpdatableError,
            "B2BCOUNTERPARTYONGOINGTAXINVOICEEXISTS" => {
                Self::B2bCounterpartyOngoingTaxInvoiceExistsError
            }
            "B2BCOUNTERPARTYIDALREADYEXISTS" => Self::B2bCounterpartyIdAlreadyExistsError,
            "B2BCOUNTERPARTYIDALREADYEXISTSBYPARTNER" => {
                Self::B2bCounterpartyIdAlreadyExistsByPartnerError
            }
            _ => return None,
        })
    }

    /// Replaces a generic unclassified response error with the B2B specific one, if any.
    pub(crate) fn refine(err: Error) -> Error {
        match err {
            Error::PortOneError(PortOneError::Unclassified { status, kind }) => {
                match Self::from_type(&kind) {
                    Some(b2b) => b2b.into(),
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
    fn documented_types_map_to_variants() {
        assert_eq!(
            B2bError::from_type("B2bTaxInvoiceNotFoundError"),
            Some(B2bError::B2bTaxInvoiceNotFoundError)
        );
        assert_eq!(
            B2bError::from_type("B2BCannotChangeTaxTypeError"),
            Some(B2bError::B2BCannotChangeTaxTypeError)
        );
        assert!(B2bError::from_type("InvalidRequestError").is_none());
        assert!(B2bError::from_type("CashReceiptAlreadyIssuedError").is_none());
    }

    #[test]
    fn refine_maps_unclassified_and_passes_the_rest() {
        let err: Error = PortOneError::Unclassified {
            status: 404,
            kind: "B2bCounterpartyNotFoundError".into(),
        }
        .into();
        assert!(matches!(
            B2bError::refine(err),
            Error::B2b(B2bError::B2bCounterpartyNotFoundError)
        ));
        let err: Error = PortOneError::Unclassified {
            status: 409,
            kind: "SomethingNew".into(),
        }
        .into();
        assert!(matches!(
            B2bError::refine(err),
            Error::PortOneError(PortOneError::Unclassified { .. })
        ));
        assert!(matches!(
            B2bError::refine(PortOneError::ForbiddenError.into()),
            Error::PortOneError(PortOneError::ForbiddenError)
        ));
    }

    #[test]
    fn parses_response_body_into_variant() {
        let body = r#"{"type":"B2bNotEnabledError","message":"off"}"#;
        let err = PortOneError::from_response(reqwest::StatusCode::FORBIDDEN, body);
        assert!(matches!(
            B2bError::refine(err.into()),
            Error::B2b(B2bError::B2bNotEnabledError)
        ));
    }
}

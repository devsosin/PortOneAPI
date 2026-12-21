# Changelog

## 0.3.1 (unreleased)

Compared with 0.3.0.

### Fixed
- Error `type` matching now accepts the real REST spelling (`PG_PROVIDER`, `PAYMENT_NOT_FOUND`, `PAYMENT_ALREADY_CANCELLED`, `B2B_COUNTERPARTY_NOT_FOUND`, …) as well as the documented one (`PgProviderError`, …) for every mapped type (shared, cancel, receipt, payment, B2B). Before, PG errors became `Unclassified` and lost `pgCode` / `pgMessage`, and `PaymentAlreadyCancelled` was never recognised.

### Added
- `Error::is_already_cancelled()`: true for `PAYMENT_ALREADY_CANCELLED` and for a PG provider error meaning "already cancelled at the PG" (KG Inicis `500626` / "기 취소 거래"; lists `errors::PG_ALREADY_CANCELLED_CODES` / `PG_ALREADY_CANCELLED_MESSAGES`), plus `PortOneError::is_pg_already_cancelled()`.

## 0.3.0 (unreleased)

Compared with 0.2.0.

### Added
- Cancel response (PORT-014): `PaymentCancellation::get_trigger`; `PaymentCancellationStatus` is now the same type as the lookup's `PaymentCancellationState` (see Breaking). `CancelPaymentBody::current_cancellable_amount` documents the duplicate partial cancel guard with an example; mock tests cover a stale `currentCancellableAmount` (409 `CancellableAmountConsistencyBrokenError`), same-key retries and non-success statuses. All documented cancel errors were already mapped to `CancelError`; none added.

### Breaking
- `features::cancel::dto::PaymentCancellationStatus` is now `#[non_exhaustive]` with an `Unknown` case (an undocumented status used to fail parsing right after a cancel went through). Add a `_` arm when matching.

## 0.2.0 (unreleased)

Compared with 0.1.0.

### Added
- `features::cancel`: payment cancel / partial cancel (`PortOneCancelService`).
- `features::webhook` (also at `portone::webhook`): Standard Webhooks signature verification.
- `features::receipt`: cash receipt issue / get / cancel / list (`get_cash_receipts`, filter incl. `pgProviders` / `pgCompanies` / `version`, paging DTOs; query is sent as URL-encoded `requestBody`), `identityNumberType` input. `features::tax_invoice`: read-only lookups.
- `docs/rest-v2/policy.md` (official common API policy, must-read) and `docs/research/cash-receipt-tax-invoice.md`: research record, tax review result, follow-up issues #12–#15.
- `errors::Error` as the crate error (`errors::ClientError` stays as an alias), `errors::Result`.
- `PaymentDetailData`: optional `receiptUrl` / `receiptUrlWithoutAuthentication` with `get_receipt_url` / `get_receipt_url_without_authentication` (backward compatible; `None` when absent).
- `features::receipt::ReceiptError::CashReceiptAlreadyIssuedError` (409 of `issue_cash_receipt`) and `Error::Receipt`. The crate does not check for duplicates; that is the caller's job (see `docs/research/cash-receipt-tax-invoice.md`).
- `features::receipt::dto::response::SelectedChannel` (+ `SelectedChannelType`, `SelectedPgProvider`) for the receipt `channel` (PORT-007). Unknown `type` / `pgProvider` values deserialize into `Unknown` and are never treated as live/success (`SelectedChannel::is_live`). `PgProvider` also implements `Deserialize`.
- `Idempotency-Key` for cash receipt issue and cancel (PORT-008). Key validation (16–256 ASCII chars, no quote/space/control) now lives in `client::request`, so every call rejects a bad key with `InvalidRequestError` before sending. A 409 `IDEMPOTENCY_OUTSTANDING_REQUEST` is surfaced as `PortOneError::IdempotencyOutstandingRequestError` and is not retried by the crate: retry later with the same key.
- B2B tax invoice and counterparty (PORT-005). `features::b2b` holds the shared parts (`B2bError` with one variant per documented `B2b*Error` type, `test` flag helper, paging types); `Error::B2b` is new. `features::tax_invoice`: `issue_tax_invoice_immediately`, `cancel_tax_invoice_issuance`, `get_tax_invoice` (typed `TaxInvoice`), `get_tax_invoices` (list, URL-encoded `requestBody`), pdf / print / popup URLs. `features::counterparty`: create / get / search / update / delete. POST / PATCH / DELETE calls take `idempotency_key: Option<&str>`. Status and other enums that come back from the API have an `Unknown` variant that is never a success state. Draft, request, reverse-issuance, send-to-nts, delete, attachment, bulk and certificate calls are not implemented (see `docs/research/cash-receipt-tax-invoice.md`).
- Tax invoice webhook: `webhook::TaxInvoiceEvent` (+ `TaxInvoiceEventType`, `TaxInvoiceEventData`), `WebhookVerifier::verify_and_parse_tax_invoice` (signature check, then parse) and `TaxInvoiceEvent::parse`; `WebhookError::InvalidPayload`. Tax invoice webhooks use the same verification as V2 webhooks (Standard Webhooks headers, console webhook secret; confirmed with PortOne by the owner, 2026-11-25; <https://developers.portone.io/opi/ko/integration/webhook/readme-v2?v=v2>), so `verify_and_parse_tax_invoice` is the recommended path; `parse` is a lower-level helper for already verified bodies.
- `PaymentStatus` (`#[non_exhaustive]`, `Unknown(String)` for undocumented values) and `PaymentDetailData::get_status()` (PORT-011). `check_status()` stays and is `true` only for `PAID`; every documented state (READY, PENDING, PAY_PENDING, VIRTUAL_ACCOUNT_ISSUED, FAILED, PARTIAL_CANCELLED, CANCELLED) now parses with its status. `PaymentAmount::vat` / `supply` are optional in the API and default to 0 when absent (a response without them used to fail to parse and look like "no payment").
- Payment lookup now exposes method / easy-pay provider / channel / cancellations / cancelled amounts / `paidAt` / `customData` (PORT-012): `PaymentDetailData::get_method`, `get_easy_pay_provider`, `get_channel` (`SelectedChannel`), `get_cancellations` (`PaymentCancellationInfo`), `get_cancelled_amount`, `get_cancelled_tax_free_amount`, `get_remaining_amount`, `get_paid_at`, `get_custom_data`; `PaymentAmount::cancelled` / `cancelled_tax_free` (0 when absent). `PaymentMethod`, `EasyPayMethod`, `EasyPayProvider`, `PaymentCancellationState` are `#[non_exhaustive]` and have an `Unknown` case; a method that cannot be read becomes `PaymentMethod::Unknown` and an unreadable channel / cancellation entry is dropped instead of making the whole lookup look like "no payment". All fields are optional, so older responses parse as before.
- `PortOnePaymentService::pre_register_payment` (`POST /payments/{paymentId}/pre-register`, PORT-010) with `PreRegisterPaymentBody` / `PreRegisterPaymentResponse`, optional `idempotency_key`, and `features::payment::PreRegisterPaymentError::AlreadyPaidError` (409) + `Error::PreRegisterPayment`. `PortOnePaymentService` gained a method, so a custom implementor of the trait must add it (the crate only implements it for `AuthedPortOneAPI`).
- Payment webhook (PORT-013): `webhook::PaymentEvent` (+ `PaymentEventType` for `Transaction.*` / `BillingKey.*`, `PaymentEventData`), `WebhookVerifier::verify_and_parse_payment` (+ `_at`; signature check, then parse) and `PaymentEvent::parse`. Unknown `type` values become `PaymentEventType::Unknown` and are never success; unknown fields are ignored. `Transaction.*` bodies without `paymentId` / `transactionId` are `InvalidPayload`.
- `PortOneAPI: Default`; CI workflow, clippy settings, `CLAUDE.md`.

### Breaking
- `issue_cash_receipt` and `cancel_cash_receipt` take an extra `idempotency_key: Option<&str>` argument (pass `None` to keep the old behavior).
- `channel` of `IssuedCashReceipt` / `CancelledCashReceipt` / `IssueFailedCashReceipt` is `SelectedChannel` / `Option<SelectedChannel>` (was `serde_json::Value`).
- `features::receipt` response `type` fields are `Option<CashReceiptType>` (was `Option<String>`); `CashReceiptType` also deserializes. `IssueCashReceiptCustomerInput` has a new field `identity_number_type`.
- `errors::Error` (`ClientError`) and `PortOneError` are `#[non_exhaustive]`; `Error` gained `Cancel`, `Receipt`, `B2b` and `Webhook` variants. Add a `_` arm when matching.
- Cancel-specific rejections (`PaymentAlreadyCancelledError`, …) are in `features::cancel::CancelError`, not `PortOneError`. Response `type`s that are not shared by all endpoints are `PortOneError::Unclassified { status, kind }` (before: mapped by status code).
- `PaymentDetailData::get_customer_name` / `get_customer_email` return `Option<&str>` (they panicked when the field was absent).
- `features::tax_invoice`: `get_tax_invoice` returns the typed `TaxInvoice` (was raw `serde_json::Value`); `TaxInvoiceLookup` / `TaxInvoiceKeyType` / `TaxInvoiceUrlResponse` now live in `tax_invoice::dto` (the first two are re-exported from `tax_invoice`). The read-only lookups are new in 0.2.0, so this only matters for code written against an unreleased build.
- Service traits declare `fn … -> impl Future<Output = …> + Send` instead of `async fn` (callers unaffected; custom implementors keep using `async fn`).
- `PaymentAmount` fields are public.

### Fixed
- `get_payment_detail` percent-encodes `paymentId`; query values use `encodeURIComponent` rules (`%20`, not `+`).
- HTTP client uses a 60s read timeout (was 10s total), as the API policy recommends.
- `with_base_url` is honored by every request (receipt and tax invoice calls used the production URL).
- `tests/portone.rs` (live call) is `#[ignore]`.

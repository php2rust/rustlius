//! `payum/core Payum/Core/Action`.
//!
//! Upstream: payum/core Payum/Core/Action

pub mod authorize_payment_action;
pub mod capture_payment_action;
pub mod execute_same_request_with_model_details_action;
pub mod gateway_aware_action;
pub mod get_currency_action;
pub mod get_token_action;
pub mod payout_payout_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_payment_action::declare();
    capture_payment_action::declare();
    execute_same_request_with_model_details_action::declare();
    gateway_aware_action::declare();
    get_currency_action::declare();
    get_token_action::declare();
    payout_payout_action::declare();
}

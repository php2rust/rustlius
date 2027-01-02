//! `payum/offline Payum/Offline/Action`.
//!
//! Upstream: payum/offline Payum/Offline/Action

pub mod authorize_action;
pub mod capture_action;
pub mod convert_payment_action;
pub mod convert_payout_action;
pub mod payout_action;
pub mod refund_action;
pub mod status_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_action::declare();
    capture_action::declare();
    convert_payment_action::declare();
    convert_payout_action::declare();
    payout_action::declare();
    refund_action::declare();
    status_action::declare();
}

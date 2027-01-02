//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action

pub mod authorize_payment_action;
pub mod capture_payment_action;
pub mod execute_same_request_with_payment_details_action;
pub mod offline;
pub mod resolve_next_route_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_payment_action::declare();
    capture_payment_action::declare();
    execute_same_request_with_payment_details_action::declare();
    offline::declare();
    resolve_next_route_action::declare();
}

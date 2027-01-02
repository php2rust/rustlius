//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Action/Offline`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Action/Offline

pub mod convert_payment_action;
pub mod resolve_next_route_action;
pub mod status_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    convert_payment_action::declare();
    resolve_next_route_action::declare();
    status_action::declare();
}

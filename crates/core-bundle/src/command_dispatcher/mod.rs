//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CommandDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandDispatcher

pub mod resend_order_confirmation_email_dispatcher;
pub mod resend_shipment_confirmation_email_dispatcher;
pub mod reset_password_dispatcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resend_order_confirmation_email_dispatcher::declare();
    resend_shipment_confirmation_email_dispatcher::declare();
    reset_password_dispatcher::declare();
}

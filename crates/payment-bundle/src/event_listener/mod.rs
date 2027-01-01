//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/EventListener

pub mod payment_method_change_event_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_method_change_event_listener::declare();
}

//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/Exception

pub mod order_total_has_changed_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_total_has_changed_exception::declare();
}

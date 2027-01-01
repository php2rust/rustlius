//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandHandler

pub mod offline;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    offline::declare();
}

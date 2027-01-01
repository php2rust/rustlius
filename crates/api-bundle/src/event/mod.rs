//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Event`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Event

pub mod order_completed;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_completed::declare();
}

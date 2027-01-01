//! `sylius/sylius src/Sylius/Bundle/ApiBundle/EventHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventHandler

pub mod order_completed_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_completed_handler::declare();
}

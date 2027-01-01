//! `sylius/sylius src/Sylius/Bundle/ReviewBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/EventListener

pub mod review_change_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    review_change_listener::declare();
}

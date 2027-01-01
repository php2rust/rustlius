//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Context

pub mod session_based_cart_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    session_based_cart_context::declare();
}

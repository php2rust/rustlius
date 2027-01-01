//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Context

pub mod customer_and_channel_based_cart_context;
pub mod customer_context;
pub mod session_and_channel_based_cart_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_and_channel_based_cart_context::declare();
    customer_context::declare();
    session_and_channel_based_cart_context::declare();
}

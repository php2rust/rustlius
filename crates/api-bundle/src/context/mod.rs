//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Context

pub mod token_based_user_context;
pub mod token_value_based_cart_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    token_based_user_context::declare();
    token_value_based_cart_context::declare();
}

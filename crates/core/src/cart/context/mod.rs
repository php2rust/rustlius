//! `sylius/sylius src/Sylius/Component/Core/Cart/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Context

pub mod shop_based_cart_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shop_based_cart_context::declare();
}

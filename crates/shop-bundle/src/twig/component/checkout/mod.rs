//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout

pub mod address;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address::declare();
}

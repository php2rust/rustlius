//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/Checkout

pub mod address_type;
pub mod select_payment_type;
pub mod select_shipping_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_type::declare();
    select_payment_type::declare();
    select_shipping_type::declare();
}

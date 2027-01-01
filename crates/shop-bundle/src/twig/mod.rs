//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig

pub mod order_item_original_price_to_display_extension;
pub mod order_payments_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_original_price_to_display_extension::declare();
    order_payments_extension::declare();
}

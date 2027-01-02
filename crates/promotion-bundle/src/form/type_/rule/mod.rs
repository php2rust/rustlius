//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Rule

pub mod cart_quantity_configuration_type;
pub mod item_total_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_quantity_configuration_type::declare();
    item_total_configuration_type::declare();
}

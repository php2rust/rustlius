//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/CatalogPromotionAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/CatalogPromotionAction

pub mod fixed_discount_action_configuration_type;
pub mod percentage_discount_action_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    fixed_discount_action_configuration_type::declare();
    percentage_discount_action_configuration_type::declare();
}

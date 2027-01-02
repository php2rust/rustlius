//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Action

pub mod fixed_discount_configuration_type;
pub mod percentage_discount_configuration_type;
pub mod unit_fixed_discount_configuration_type;
pub mod unit_percentage_discount_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    fixed_discount_configuration_type::declare();
    percentage_discount_configuration_type::declare();
    unit_fixed_discount_configuration_type::declare();
    unit_percentage_discount_configuration_type::declare();
}

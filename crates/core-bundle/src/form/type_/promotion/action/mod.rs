//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Action

pub mod channel_based_fixed_discount_configuration_type;
pub mod channel_based_percentage_discount_configuration_type;
pub mod channel_based_unit_fixed_discount_configuration_type;
pub mod channel_based_unit_percentage_discount_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_fixed_discount_configuration_type::declare();
    channel_based_percentage_discount_configuration_type::declare();
    channel_based_unit_fixed_discount_configuration_type::declare();
    channel_based_unit_percentage_discount_configuration_type::declare();
}

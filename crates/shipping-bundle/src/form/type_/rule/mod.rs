//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Rule

pub mod total_weight_greater_than_or_equal_configuration_type;
pub mod total_weight_less_than_or_equal_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    total_weight_greater_than_or_equal_configuration_type::declare();
    total_weight_less_than_or_equal_configuration_type::declare();
}

//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Calculator

pub mod flat_rate_configuration_type;
pub mod per_unit_rate_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    flat_rate_configuration_type::declare();
    per_unit_rate_configuration_type::declare();
}

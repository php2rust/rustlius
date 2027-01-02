//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping/Calculator

pub mod channel_based_flat_rate_configuration_type;
pub mod channel_based_per_unit_rate_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_flat_rate_configuration_type::declare();
    channel_based_per_unit_rate_configuration_type::declare();
}

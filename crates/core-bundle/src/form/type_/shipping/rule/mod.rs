//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping/Rule

pub mod channel_based_order_total_greater_than_or_equal_configuration_type;
pub mod channel_based_order_total_less_than_or_equal_configuration_type;
pub mod order_total_greater_than_or_equal_configuration_type;
pub mod order_total_less_than_or_equal_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_order_total_greater_than_or_equal_configuration_type::declare();
    channel_based_order_total_less_than_or_equal_configuration_type::declare();
    order_total_greater_than_or_equal_configuration_type::declare();
    order_total_less_than_or_equal_configuration_type::declare();
}

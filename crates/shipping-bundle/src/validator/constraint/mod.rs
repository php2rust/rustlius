//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/Constraint`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator/Constraint

pub mod shipping_method_calculator_exists;
pub mod shipping_method_rule;
pub mod valid_delivery_time_range;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipping_method_calculator_exists::declare();
    shipping_method_rule::declare();
    valid_delivery_time_range::declare();
}

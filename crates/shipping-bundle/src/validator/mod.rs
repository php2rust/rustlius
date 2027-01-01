//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Validator

pub mod constraint;
pub mod groups_generator;
pub mod shipping_method_calculator_exists_validator;
pub mod shipping_method_rule_validator;
pub mod valid_delivery_time_range_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraint::declare();
    groups_generator::declare();
    shipping_method_calculator_exists_validator::declare();
    shipping_method_rule_validator::declare();
    valid_delivery_time_range_validator::declare();
}

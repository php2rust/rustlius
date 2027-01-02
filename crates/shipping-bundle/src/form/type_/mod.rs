//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type

pub mod abstract_configurable_shipping_method_element_type;
pub mod calculator;
pub mod calculator_choice_type;
pub mod core;
pub mod rule;
pub mod shipment_ship_type;
pub mod shipment_type;
pub mod shipping_category_choice_type;
pub mod shipping_category_type;
pub mod shipping_method_choice_type;
pub mod shipping_method_rule_choice_type;
pub mod shipping_method_rule_collection_type;
pub mod shipping_method_rule_type;
pub mod shipping_method_translation_type;
pub mod shipping_method_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_configurable_shipping_method_element_type::declare();
    calculator::declare();
    calculator_choice_type::declare();
    core::declare();
    rule::declare();
    shipment_ship_type::declare();
    shipment_type::declare();
    shipping_category_choice_type::declare();
    shipping_category_type::declare();
    shipping_method_choice_type::declare();
    shipping_method_rule_choice_type::declare();
    shipping_method_rule_collection_type::declare();
    shipping_method_rule_type::declare();
    shipping_method_translation_type::declare();
    shipping_method_type::declare();
}

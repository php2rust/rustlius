//! The models.

pub mod shipment;
pub mod shipment_unit;
pub mod shipping_category;
pub mod shipping_method;
pub mod shipping_method_rule;
pub mod shipping_method_translation;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    shipment::declare();
    shipment_unit::declare();
    shipping_category::declare();
    shipping_method::declare();
    shipping_method_rule::declare();
    shipping_method_translation::declare();
}

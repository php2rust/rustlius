//! The models.

pub mod product;
pub mod product_association;
pub mod product_association_type;
pub mod product_association_type_translation;
pub mod product_attribute;
pub mod product_attribute_translation;
pub mod product_attribute_value;
pub mod product_option;
pub mod product_option_translation;
pub mod product_option_value;
pub mod product_option_value_translation;
pub mod product_translation;
pub mod product_variant;
pub mod product_variant_translation;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product::declare();
    product_association::declare();
    product_association_type::declare();
    product_association_type_translation::declare();
    product_attribute::declare();
    product_attribute_translation::declare();
    product_attribute_value::declare();
    product_option::declare();
    product_option_translation::declare();
    product_option_value::declare();
    product_option_value_translation::declare();
    product_translation::declare();
    product_variant::declare();
    product_variant_translation::declare();
}

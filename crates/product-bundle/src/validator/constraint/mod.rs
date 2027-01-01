//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Validator/Constraint`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Validator/Constraint

pub mod product_variant_combination;
pub mod product_variant_option_values_configuration;
pub mod unique_simple_product_code;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_variant_combination::declare();
    product_variant_option_values_configuration::declare();
    unique_simple_product_code::declare();
}

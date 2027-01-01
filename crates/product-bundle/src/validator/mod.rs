//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Validator

pub mod constraint;
pub mod product_variant_combination_validator;
pub mod product_variant_option_values_configuration_validator;
pub mod unique_simple_product_code_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraint::declare();
    product_variant_combination_validator::declare();
    product_variant_option_values_configuration_validator::declare();
    unique_simple_product_code_validator::declare();
}

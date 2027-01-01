//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM

mod jsonb_array_elements_text;
pub mod product_association_repository;
pub mod product_association_type_repository;
pub mod product_association_type_translation_repository;
pub mod product_attribute_repository;
pub mod product_attribute_translation_repository;
pub mod product_attribute_value_repository;
pub mod product_option_repository;
pub mod product_option_translation_repository;
pub mod product_option_value_repository;
pub mod product_option_value_translation_repository;
pub mod product_repository;
pub mod product_translation_repository;
pub mod product_variant_repository;
pub mod product_variant_translation_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    jsonb_array_elements_text::declare();
    product_association_repository::declare();
    product_association_type_repository::declare();
    product_association_type_translation_repository::declare();
    product_attribute_repository::declare();
    product_attribute_translation_repository::declare();
    product_attribute_value_repository::declare();
    product_option_repository::declare();
    product_option_translation_repository::declare();
    product_option_value_repository::declare();
    product_option_value_translation_repository::declare();
    product_repository::declare();
    product_translation_repository::declare();
    product_variant_repository::declare();
    product_variant_translation_repository::declare();
}

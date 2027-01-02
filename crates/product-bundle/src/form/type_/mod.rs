//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type

pub mod product_association_type;
pub mod product_association_type_choice_type;
pub mod product_association_type_translation_type;
pub mod product_association_type_type;
pub mod product_associations_type;
pub mod product_attribute_choice_type;
pub mod product_attribute_translation_type;
pub mod product_attribute_type;
pub mod product_attribute_value_type;
pub mod product_autocomplete_choice_type;
pub mod product_choice_type;
pub mod product_code_choice_type;
pub mod product_generate_variants_type;
pub mod product_option_autocomplete_type;
pub mod product_option_translation_type;
pub mod product_option_type;
pub mod product_option_value_choice_type;
pub mod product_option_value_collection_type;
pub mod product_option_value_translation_type;
pub mod product_option_value_type;
pub mod product_translation_type;
pub mod product_type;
pub mod product_variant_choice_type;
pub mod product_variant_generation_type;
pub mod product_variant_match_type;
pub mod product_variant_translation_type;
pub mod product_variant_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_association_type::declare();
    product_association_type_choice_type::declare();
    product_association_type_translation_type::declare();
    product_association_type_type::declare();
    product_associations_type::declare();
    product_attribute_choice_type::declare();
    product_attribute_translation_type::declare();
    product_attribute_type::declare();
    product_attribute_value_type::declare();
    product_autocomplete_choice_type::declare();
    product_choice_type::declare();
    product_code_choice_type::declare();
    product_generate_variants_type::declare();
    product_option_autocomplete_type::declare();
    product_option_translation_type::declare();
    product_option_type::declare();
    product_option_value_choice_type::declare();
    product_option_value_collection_type::declare();
    product_option_value_translation_type::declare();
    product_option_value_type::declare();
    product_translation_type::declare();
    product_type::declare();
    product_variant_choice_type::declare();
    product_variant_generation_type::declare();
    product_variant_match_type::declare();
    product_variant_translation_type::declare();
    product_variant_type::declare();
}

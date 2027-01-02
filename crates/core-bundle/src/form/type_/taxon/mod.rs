//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Taxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Taxon

pub mod product_taxon_autocomplete_choice_type;
pub mod taxon_image_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_taxon_autocomplete_choice_type::declare();
    taxon_image_type::declare();
}

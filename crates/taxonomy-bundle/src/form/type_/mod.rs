//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Form/Type

pub mod taxon_autocomplete_choice_type;
pub mod taxon_position_type;
pub mod taxon_translation_type;
pub mod taxon_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_autocomplete_choice_type::declare();
    taxon_position_type::declare();
    taxon_translation_type::declare();
    taxon_type::declare();
}

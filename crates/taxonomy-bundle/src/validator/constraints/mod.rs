//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Validator/Constraints

pub mod taxon_parent_relation;
pub mod taxon_parent_relation_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_parent_relation::declare();
    taxon_parent_relation_validator::declare();
}

//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Rule

pub mod contains_product_configuration_type_extension;
pub mod has_taxon_configuration_type_extension;
pub mod total_of_items_from_taxon_configuration_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    contains_product_configuration_type_extension::declare();
    has_taxon_configuration_type_extension::declare();
    total_of_items_from_taxon_configuration_type_extension::declare();
}

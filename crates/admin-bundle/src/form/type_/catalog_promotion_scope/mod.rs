//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CatalogPromotionScope`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CatalogPromotionScope

pub mod for_products_scope_configuration_type;
pub mod for_taxons_scope_configuration_type;
pub mod for_variants_scope_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    for_products_scope_configuration_type::declare();
    for_taxons_scope_configuration_type::declare();
    for_variants_scope_configuration_type::declare();
}

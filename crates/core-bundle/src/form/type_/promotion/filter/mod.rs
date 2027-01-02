//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Filter

pub mod product_filter_configuration_type;
pub mod taxon_filter_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_filter_configuration_type::declare();
    taxon_filter_configuration_type::declare();
}

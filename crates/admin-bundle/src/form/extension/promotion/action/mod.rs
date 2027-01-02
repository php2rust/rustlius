//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Action

pub mod product_filter_configuration_type_extension;
pub mod taxon_filter_configuration_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_filter_configuration_type_extension::declare();
    taxon_filter_configuration_type_extension::declare();
}

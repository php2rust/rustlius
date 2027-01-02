//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product/Form

pub mod product_taxons_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_taxons_component::declare();
}

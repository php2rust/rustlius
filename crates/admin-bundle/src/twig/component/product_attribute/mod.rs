//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/ProductAttribute`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/ProductAttribute

pub mod form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_component::declare();
}

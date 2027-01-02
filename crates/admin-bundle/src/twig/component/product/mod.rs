//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product

pub mod form;
pub mod form_component;
pub mod product_attribute_autocomplete_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form::declare();
    form_component::declare();
    product_attribute_autocomplete_component::declare();
}

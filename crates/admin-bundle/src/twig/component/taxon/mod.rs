//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Taxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Taxon

pub mod delete_component;
pub mod form_component;
pub mod tree_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    delete_component::declare();
    form_component::declare();
    tree_component::declare();
}

//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Promotion

pub mod form_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_component::declare();
}

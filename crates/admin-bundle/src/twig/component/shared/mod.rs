//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared

pub mod navbar;
pub mod render_entity_with_template_component;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    navbar::declare();
    render_entity_with_template_component::declare();
}

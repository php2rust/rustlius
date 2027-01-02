//! `sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component

pub mod live_collection;
pub mod resource_form_component;
pub mod resource_live_prop;
pub mod template_prop;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_form_component::declare();
}

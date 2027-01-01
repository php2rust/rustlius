//! `sylius/twig-hooks src/Provider`.
//!
//! Upstream: sylius/twig-hooks src/Provider

pub mod component_props_provider;
pub mod default_configuration_provider;
pub mod default_context_provider;
pub mod exception;
pub mod template_configuration_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    component_props_provider::declare();
    default_configuration_provider::declare();
    default_context_provider::declare();
    exception::declare();
    template_configuration_provider::declare();
}

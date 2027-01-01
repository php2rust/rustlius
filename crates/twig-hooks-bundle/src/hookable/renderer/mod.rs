//! `sylius/twig-hooks src/Hookable/Renderer`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Renderer

pub mod composite_hookable_renderer;
pub mod debug;
pub mod exception;
pub mod hookable_component_renderer;
pub mod hookable_template_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_hookable_renderer::declare();
    debug::declare();
    exception::declare();
    hookable_component_renderer::declare();
    hookable_template_renderer::declare();
}

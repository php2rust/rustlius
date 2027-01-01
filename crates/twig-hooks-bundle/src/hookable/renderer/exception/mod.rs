//! `sylius/twig-hooks src/Hookable/Renderer/Exception`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Renderer/Exception

pub mod hook_render_exception;
pub mod no_supported_renderer_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hook_render_exception::declare();
    no_supported_renderer_exception::declare();
}

//! `sylius/twig-hooks src/Hook/Renderer`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Renderer

pub mod debug;
pub mod hook_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    debug::declare();
    hook_renderer::declare();
}

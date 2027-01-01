//! `sylius/twig-hooks src/Hookable/Renderer/Debug`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Renderer/Debug

pub mod hookable_debug_comment_renderer;
pub mod hookable_profiler_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hookable_debug_comment_renderer::declare();
    hookable_profiler_renderer::declare();
}

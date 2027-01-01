//! `sylius/twig-hooks src/Hook/Renderer/Debug`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Renderer/Debug

pub mod hook_debug_comment_renderer;
pub mod hook_profiler_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hook_debug_comment_renderer::declare();
    hook_profiler_renderer::declare();
}

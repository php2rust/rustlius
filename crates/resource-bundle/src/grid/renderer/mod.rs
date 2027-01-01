//! `sylius/resource-bundle src/Bundle/Grid/Renderer`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Grid/Renderer

pub mod twig_bulk_action_grid_renderer;
pub mod twig_grid_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    twig_bulk_action_grid_renderer::declare();
    twig_grid_renderer::declare();
}

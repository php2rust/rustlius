//! `knplabs/knp-menu src/Knp/Menu/Renderer`.
//!
//! Upstream: knplabs/knp-menu src/Knp/Menu/Renderer

pub mod array_access_provider;
pub mod list_renderer;
pub mod psr_provider;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod renderer;
pub mod twig_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_access_provider::declare();
    renderer::declare();
    list_renderer::declare();
    psr_provider::declare();
    twig_renderer::declare();
}

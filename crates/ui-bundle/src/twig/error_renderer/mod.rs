//! `sylius/sylius src/Sylius/Bundle/UiBundle/Twig/ErrorRenderer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/ErrorRenderer

pub mod twig_error_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    twig_error_renderer::declare();
}

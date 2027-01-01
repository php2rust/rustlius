//! `sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Ux`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Ux

pub mod component_template_finder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    component_template_finder::declare();
}

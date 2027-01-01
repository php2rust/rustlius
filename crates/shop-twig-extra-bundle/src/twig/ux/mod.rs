//! `sylius/twig-extra src/Twig/Ux`.
//!
//! Upstream: sylius/twig-extra src/Twig/Ux

pub mod component_template_finder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    component_template_finder::declare();
}

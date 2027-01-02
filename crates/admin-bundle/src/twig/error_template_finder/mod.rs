//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ErrorTemplateFinder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ErrorTemplateFinder

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod error_template_finder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    error_template_finder::declare();
}

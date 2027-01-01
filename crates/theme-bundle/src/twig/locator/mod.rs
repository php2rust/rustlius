//! `sylius/theme-bundle src/Twig/Locator`.
//!
//! Upstream: sylius/theme-bundle src/Twig/Locator

pub mod application_template_locator;
pub mod composite_template_locator;
pub mod hierarchical_template_locator;
pub mod legacy_application_template_locator;
pub mod legacy_namespaced_template_locator;
pub mod namespaced_template_locator;
pub mod template_not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    application_template_locator::declare();
    composite_template_locator::declare();
    hierarchical_template_locator::declare();
    legacy_application_template_locator::declare();
    legacy_namespaced_template_locator::declare();
    namespaced_template_locator::declare();
    template_not_found_exception::declare();
}

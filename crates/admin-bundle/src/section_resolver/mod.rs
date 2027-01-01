//! `sylius/sylius src/Sylius/Bundle/AdminBundle/SectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/SectionResolver

pub mod admin_section;
pub mod admin_uri_based_section_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_section::declare();
    admin_uri_based_section_resolver::declare();
}

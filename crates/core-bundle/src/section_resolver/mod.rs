//! `sylius/sylius src/Sylius/Bundle/CoreBundle/SectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/SectionResolver

pub mod section_cannot_be_resolved_exception;
pub mod uri_based_section_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    section_cannot_be_resolved_exception::declare();
    uri_based_section_provider::declare();
}

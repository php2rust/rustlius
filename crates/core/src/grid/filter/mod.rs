//! `sylius/sylius src/Sylius/Component/Core/Grid/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Grid/Filter

pub mod resource_autocomplete_filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_autocomplete_filter::declare();
}

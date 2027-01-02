//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Grid/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Grid/Filter

pub mod resource_autocomplete_filter_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_autocomplete_filter_type::declare();
}

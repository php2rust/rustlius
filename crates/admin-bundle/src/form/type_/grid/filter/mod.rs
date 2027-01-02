//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/Grid/Filter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/Grid/Filter

pub mod ux_autocomplete_filter_type;
pub mod ux_translatable_autocomplete_filter_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    ux_autocomplete_filter_type::declare();
    ux_translatable_autocomplete_filter_type::declare();
}

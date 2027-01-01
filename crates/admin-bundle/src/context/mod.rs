//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Context

pub mod admin_based_locale_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_based_locale_context::declare();
}

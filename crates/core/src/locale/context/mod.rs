//! `sylius/sylius src/Sylius/Component/Core/Locale/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Locale/Context

pub mod storage_based_locale_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    storage_based_locale_context::declare();
}

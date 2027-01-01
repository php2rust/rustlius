//! `sylius/sylius src/Sylius/Component/Core/Locale`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Locale

pub mod context;
pub mod locale_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
    locale_storage::declare();
}

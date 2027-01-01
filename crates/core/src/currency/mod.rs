//! `sylius/sylius src/Sylius/Component/Core/Currency`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Currency

pub mod context;
pub mod currency_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
    currency_storage::declare();
}

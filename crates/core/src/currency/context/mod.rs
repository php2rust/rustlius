//! `sylius/sylius src/Sylius/Component/Core/Currency/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Currency/Context

pub mod channel_aware_currency_context;
pub mod storage_based_currency_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_aware_currency_context::declare();
    storage_based_currency_context::declare();
}

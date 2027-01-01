//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Remover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Remover

pub mod channel_pricing_log_entries_remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_pricing_log_entries_remover::declare();
}

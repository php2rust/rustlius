//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandDispatcher

pub mod batched_apply_lowest_price_on_channel_pricings_command_dispatcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    batched_apply_lowest_price_on_channel_pricings_command_dispatcher::declare();
}

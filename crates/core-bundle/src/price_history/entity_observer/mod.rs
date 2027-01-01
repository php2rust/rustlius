//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EntityObserver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EntityObserver

pub mod create_log_entry_on_price_change_observer;
pub mod process_lowest_prices_on_channel_change_observer;
pub mod process_lowest_prices_on_channel_price_history_config_change_observer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    create_log_entry_on_price_change_observer::declare();
    process_lowest_prices_on_channel_change_observer::declare();
    process_lowest_prices_on_channel_price_history_config_change_observer::declare();
}

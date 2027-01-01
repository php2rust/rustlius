//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandHandler

pub mod apply_lowest_price_on_channel_pricings_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_lowest_price_on_channel_pricings_handler::declare();
}

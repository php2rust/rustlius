//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Command

pub mod apply_lowest_price_on_channel_pricings;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_lowest_price_on_channel_pricings::declare();
}

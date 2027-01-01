//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Logger`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Logger

pub mod price_change_logger;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    price_change_logger::declare();
}

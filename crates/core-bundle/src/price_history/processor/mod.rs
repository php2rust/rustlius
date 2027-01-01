//! `sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Processor

pub mod product_lowest_price_before_discount_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_lowest_price_before_discount_processor::declare();
}

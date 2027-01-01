//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Query`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Query

pub mod get_customer_statistics;
pub mod get_statistics;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    get_customer_statistics::declare();
    get_statistics::declare();
}

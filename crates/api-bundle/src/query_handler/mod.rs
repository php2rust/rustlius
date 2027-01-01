//! `sylius/sylius src/Sylius/Bundle/ApiBundle/QueryHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/QueryHandler

pub mod get_customer_statistics_handler;
pub mod get_statistics_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    get_customer_statistics_handler::declare();
    get_statistics_handler::declare();
}

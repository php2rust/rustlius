//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Processor

pub mod route_parameters_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    route_parameters_processor::declare();
}

//! `sylius/sylius src/Sylius/Component/Order/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Processor

pub mod composite_order_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_order_processor::declare();
}

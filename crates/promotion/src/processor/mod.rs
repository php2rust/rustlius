//! `sylius/sylius src/Sylius/Component/Promotion/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Processor

pub mod promotion_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_processor::declare();
}

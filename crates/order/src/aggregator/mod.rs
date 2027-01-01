//! `sylius/sylius src/Sylius/Component/Order/Aggregator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Aggregator

pub mod adjustments_by_label_aggregator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adjustments_by_label_aggregator::declare();
}

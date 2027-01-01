//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Order/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Order/Checker

pub mod order_promotions_integrity_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_promotions_integrity_checker::declare();
}

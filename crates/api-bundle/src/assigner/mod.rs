//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Assigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Assigner

pub mod order_promotion_code_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_promotion_code_assigner::declare();
}

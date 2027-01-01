//! `sylius/sylius src/Sylius/Component/Product/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Checker

pub mod product_variants_parity_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_variants_parity_checker::declare();
}

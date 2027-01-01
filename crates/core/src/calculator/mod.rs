//! `sylius/sylius src/Sylius/Component/Core/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Calculator

pub mod product_variant_price_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_variant_price_calculator::declare();
}

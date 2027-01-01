//! `sylius/sylius src/Sylius/Component/Review/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Calculator

pub mod average_rating_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    average_rating_calculator::declare();
}

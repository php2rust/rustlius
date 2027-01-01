//! `sylius/sylius src/Sylius/Component/Core/Shipping`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping

pub mod calculator;
pub mod checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    calculator::declare();
    checker::declare();
}

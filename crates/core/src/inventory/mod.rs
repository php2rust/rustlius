//! `sylius/sylius src/Sylius/Component/Core/Inventory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory

pub mod checker;
pub mod exception;
pub mod operator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checker::declare();
    exception::declare();
    operator::declare();
}

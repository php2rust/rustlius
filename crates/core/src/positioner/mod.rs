//! `sylius/sylius src/Sylius/Component/Core/Positioner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Positioner

pub mod positioner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    positioner::declare();
}

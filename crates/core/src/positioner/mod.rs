//! `sylius/sylius src/Sylius/Component/Core/Positioner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Positioner

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod positioner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    positioner::declare();
}

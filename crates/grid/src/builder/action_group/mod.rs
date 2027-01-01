//! `sylius/grid src/Component/Builder/ActionGroup`.
//!
//! Upstream: sylius/grid src/Component/Builder/ActionGroup

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod action_group;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action_group::declare();
}

//! `sylius/resource/Context`.
//!
//! Upstream: sylius/resource/Context

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod context;
pub mod initiator;
pub mod option;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
    initiator::declare();
    option::declare();
}

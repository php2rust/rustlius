//! `sylius/resource/Factory`.
//!
//! Upstream: sylius/resource/Factory

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod factory;
pub mod translatable_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    translatable_factory::declare();
}

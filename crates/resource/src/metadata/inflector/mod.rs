//! `sylius/resource/Metadata/Inflector`.
//!
//! Upstream: sylius/resource/Metadata/Inflector

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod inflector;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    inflector::declare();
}

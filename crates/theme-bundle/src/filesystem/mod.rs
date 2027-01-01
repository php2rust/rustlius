//! `sylius/theme-bundle src/Filesystem`.
//!
//! Upstream: sylius/theme-bundle src/Filesystem

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod filesystem;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filesystem::declare();
}

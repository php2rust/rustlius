//! `sylius/theme-bundle src/Filesystem`.
//!
//! Upstream: sylius/theme-bundle src/Filesystem

pub mod filesystem;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filesystem::declare();
}

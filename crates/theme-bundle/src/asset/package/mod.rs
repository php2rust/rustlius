//! `sylius/theme-bundle src/Asset/Package`.
//!
//! Upstream: sylius/theme-bundle src/Asset/Package

pub mod path_package;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    path_package::declare();
}

//! `sylius/theme-bundle src/Asset`.
//!
//! Upstream: sylius/theme-bundle src/Asset

pub mod installer;
pub mod package;
pub mod path_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    installer::declare();
    package::declare();
    path_resolver::declare();
}

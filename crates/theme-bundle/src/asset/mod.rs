//! `sylius/theme-bundle src/Asset`.
//!
//! Upstream: sylius/theme-bundle src/Asset

pub mod path_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    path_resolver::declare();
}

//! `sylius/theme-bundle src/Repository`.
//!
//! Upstream: sylius/theme-bundle src/Repository

pub mod in_memory_theme_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    in_memory_theme_repository::declare();
}

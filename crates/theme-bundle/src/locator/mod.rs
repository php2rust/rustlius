//! `sylius/theme-bundle src/Locator`.
//!
//! Upstream: sylius/theme-bundle src/Locator

pub mod recursive_file_locator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    recursive_file_locator::declare();
}

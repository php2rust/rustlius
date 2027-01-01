//! `sylius/theme-bundle src/Loader`.
//!
//! Upstream: sylius/theme-bundle src/Loader

pub mod circular_dependency_checker;
pub mod circular_dependency_found_exception;
pub mod theme_loader;
pub mod theme_loading_failed_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    circular_dependency_checker::declare();
    circular_dependency_found_exception::declare();
    theme_loader::declare();
    theme_loading_failed_exception::declare();
}

//! `sylius/theme-bundle src/HierarchyProvider`.
//!
//! Upstream: sylius/theme-bundle src/HierarchyProvider

pub mod noop_theme_hierarchy_provider;
pub mod theme_hierarchy_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    noop_theme_hierarchy_provider::declare();
    theme_hierarchy_provider::declare();
}

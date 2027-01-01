//! `sylius/resource-bundle src/Bundle/Grid/Controller`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Grid/Controller

pub mod resources_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resources_resolver::declare();
}

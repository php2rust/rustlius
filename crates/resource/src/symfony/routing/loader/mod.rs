//! `sylius/resource/Symfony/Routing/Loader`.
//!
//! Upstream: sylius/resource/Symfony/Routing/Loader

pub mod resource_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_loader::declare();
}

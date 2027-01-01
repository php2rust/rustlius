//! `sylius/resource/Symfony/Routing/Factory/Resource`.
//!
//! Upstream: sylius/resource/Symfony/Routing/Factory/Resource

pub mod resource_route_collection_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource_route_collection_factory::declare();
}

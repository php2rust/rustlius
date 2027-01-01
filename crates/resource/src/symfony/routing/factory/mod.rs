//! `sylius/resource/Symfony/Routing/Factory`.
//!
//! Upstream: sylius/resource/Symfony/Routing/Factory

pub mod attributes_operation_route_factory;
pub mod operation_route_factory;
pub mod resource;
pub mod route_name;
pub mod route_path;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attributes_operation_route_factory::declare();
    operation_route_factory::declare();
    resource::declare();
    route_name::declare();
    route_path::declare();
}

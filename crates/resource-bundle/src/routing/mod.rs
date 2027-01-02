//! `sylius/resource-bundle src/Bundle/Routing`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Routing

pub mod configuration;
pub mod crud_routes_attributes_loader;
pub mod resource_loader;
pub mod route_attributes_factory;
pub mod route_factory;
pub mod routes_attributes_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    crud_routes_attributes_loader::declare();
    route_attributes_factory::declare();
    route_factory::declare();
    routes_attributes_loader::declare();
}

//! `sylius/resource/Symfony/Routing/Factory/RoutePath`.
//!
//! Upstream: sylius/resource/Symfony/Routing/Factory/RoutePath

pub mod bulk_operation_route_path_factory;
pub mod collection_operation_route_path_factory;
pub mod create_operation_route_path_factory;
pub mod delete_operation_route_path_factory;
pub mod operation_route_path_factory;
pub mod show_operation_route_path_factory;
pub mod update_operation_route_path_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    bulk_operation_route_path_factory::declare();
    collection_operation_route_path_factory::declare();
    create_operation_route_path_factory::declare();
    delete_operation_route_path_factory::declare();
    operation_route_path_factory::declare();
    show_operation_route_path_factory::declare();
    update_operation_route_path_factory::declare();
}

//! `sylius/resource/Symfony/Routing/Factory/RouteName`.
//!
//! Upstream: sylius/resource/Symfony/Routing/Factory/RouteName

pub mod operation_route_name_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operation_route_name_factory::declare();
}

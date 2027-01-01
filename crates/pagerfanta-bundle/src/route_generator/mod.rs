//! `babdev/pagerfanta-bundle src/RouteGenerator`.
//!
//! Upstream: babdev/pagerfanta-bundle src/RouteGenerator

pub mod request_aware_position_route_generator_factory;
pub mod request_aware_route_generator_factory;
pub mod resolves_route_generator_options;
pub mod router_aware_position_route_generator;
pub mod router_aware_route_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_aware_position_route_generator_factory::declare();
    request_aware_route_generator_factory::declare();
    router_aware_position_route_generator::declare();
    router_aware_route_generator::declare();
}

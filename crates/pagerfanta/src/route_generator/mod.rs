//! `pagerfanta/pagerfanta lib/Core/RouteGenerator`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/RouteGenerator

pub mod page_number_route_generator;
pub mod page_route_generator_wrapper;
pub mod position_route_generator_decorator;
pub mod route_generator_decorator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    page_number_route_generator::declare();
    page_route_generator_wrapper::declare();
    position_route_generator_decorator::declare();
    route_generator_decorator::declare();
}

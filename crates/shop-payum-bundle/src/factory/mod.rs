//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Factory

pub mod authorize_factory;
pub mod capture_factory;
pub mod get_status_factory;
pub mod resolve_next_route_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_factory::declare();
    capture_factory::declare();
    get_status_factory::declare();
    resolve_next_route_factory::declare();
}

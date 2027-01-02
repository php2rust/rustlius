//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Request`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Request

pub mod get_status;
pub mod resolve_next_route;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    get_status::declare();
    resolve_next_route::declare();
}

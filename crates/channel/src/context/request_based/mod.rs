//! `sylius/sylius src/Sylius/Component/Channel/Context/RequestBased`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/RequestBased

pub mod channel_context;
pub mod composite_request_resolver;
pub mod hostname_based_request_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_context::declare();
    composite_request_resolver::declare();
    hostname_based_request_resolver::declare();
}

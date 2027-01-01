//! `sylius/sylius src/Sylius/Component/Channel/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context

pub mod cached_per_request_channel_context;
pub mod channel_not_found_exception;
pub mod composite_channel_context;
pub mod request_based;
pub mod single_channel_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cached_per_request_channel_context::declare();
    channel_not_found_exception::declare();
    composite_channel_context::declare();
    request_based::declare();
    single_channel_context::declare();
}

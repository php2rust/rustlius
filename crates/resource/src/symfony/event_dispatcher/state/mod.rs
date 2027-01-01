//! `sylius/resource/Symfony/EventDispatcher/State`.
//!
//! Upstream: sylius/resource/Symfony/EventDispatcher/State

pub mod dispatch_post_read_event_provider;
pub mod dispatch_post_write_event_processor;
pub mod dispatch_pre_write_event_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    dispatch_post_read_event_provider::declare();
    dispatch_post_write_event_processor::declare();
    dispatch_pre_write_event_processor::declare();
}

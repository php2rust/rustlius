//! `symfony/webpack-encore-bundle src/EventListener`.
//!
//! Upstream: symfony/webpack-encore-bundle src/EventListener

pub mod exception_listener;
pub mod pre_load_assets_event_listener;
pub mod reset_assets_event_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    exception_listener::declare();
    pre_load_assets_event_listener::declare();
    reset_assets_event_listener::declare();
}

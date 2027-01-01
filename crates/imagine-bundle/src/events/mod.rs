//! `liip/imagine-bundle/Events`.
//!
//! Upstream: liip/imagine-bundle/Events

pub mod cache_remove_event;
pub mod cache_resolve_event;
pub mod cache_store_event;
pub mod filter_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cache_remove_event::declare();
    cache_resolve_event::declare();
    cache_store_event::declare();
    filter_event::declare();
}

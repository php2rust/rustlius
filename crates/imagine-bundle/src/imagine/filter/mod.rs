//! `liip/imagine-bundle/Imagine/Filter`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter

pub mod filter_configuration;
pub mod filter_manager;
pub mod loader;
pub mod post_processor;
pub mod relative_resize;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter_configuration::declare();
    filter_manager::declare();
    loader::declare();
    post_processor::declare();
    relative_resize::declare();
}

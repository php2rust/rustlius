//! `symfony/webpack-encore-bundle src/Asset`.
//!
//! Upstream: symfony/webpack-encore-bundle src/Asset

pub mod entrypoint_lookup;
pub mod entrypoint_lookup_collection;
pub mod tag_renderer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    entrypoint_lookup::declare();
    entrypoint_lookup_collection::declare();
    tag_renderer::declare();
}

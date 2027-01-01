//! `symfony/webpack-encore-bundle src/CacheWarmer`.
//!
//! Upstream: symfony/webpack-encore-bundle src/CacheWarmer

pub mod base_cache_warmer;
pub mod entrypoint_cache_warmer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    base_cache_warmer::declare();
    entrypoint_cache_warmer::declare();
}

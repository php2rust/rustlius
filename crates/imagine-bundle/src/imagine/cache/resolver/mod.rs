//! `liip/imagine-bundle/Imagine/Cache/Resolver`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Resolver

pub mod no_cache_web_path_resolver;
pub mod web_path_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    no_cache_web_path_resolver::declare();
    web_path_resolver::declare();
}

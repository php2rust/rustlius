//! `liip/imagine-bundle/Imagine/Cache`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache

pub mod cache_manager;
pub mod helper;
pub mod resolver;
pub mod signer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cache_manager::declare();
    helper::declare();
    resolver::declare();
    signer::declare();
}

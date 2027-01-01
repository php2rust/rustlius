//! `liip/imagine-bundle/Imagine`.
//!
//! Upstream: liip/imagine-bundle/Imagine

pub mod cache;
pub mod filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cache::declare();
    filter::declare();
}

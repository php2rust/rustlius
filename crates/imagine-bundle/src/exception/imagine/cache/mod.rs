//! `liip/imagine-bundle/Exception/Imagine/Cache`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Cache

pub mod resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resolver::declare();
}

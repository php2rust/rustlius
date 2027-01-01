//! `liip/imagine-bundle/Exception/Binary`.
//!
//! Upstream: liip/imagine-bundle/Exception/Binary

pub mod loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    loader::declare();
}

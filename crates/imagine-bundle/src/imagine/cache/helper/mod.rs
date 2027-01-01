//! `liip/imagine-bundle/Imagine/Cache/Helper`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Helper

pub mod path_helper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    path_helper::declare();
}

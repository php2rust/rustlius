//! `liip/imagine-bundle/Exception/Config`.
//!
//! Upstream: liip/imagine-bundle/Exception/Config

pub mod filter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter::declare();
}

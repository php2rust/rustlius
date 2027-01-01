//! `liip/imagine-bundle/Templating`.
//!
//! Upstream: liip/imagine-bundle/Templating

pub mod filter;
pub mod filter_extension;
pub mod lazy_filter_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filter_extension::declare();
    lazy_filter_extension::declare();
}

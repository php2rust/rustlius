//! `liip/imagine-bundle/Exception/Imagine/Filter`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Filter

pub mod load_filter_exception;
pub mod non_existing_filter_exception;
pub mod post_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    load_filter_exception::declare();
    non_existing_filter_exception::declare();
    post_processor::declare();
}

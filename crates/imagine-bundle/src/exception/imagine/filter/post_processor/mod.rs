//! `liip/imagine-bundle/Exception/Imagine/Filter/PostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Filter/PostProcessor

pub mod invalid_option_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    invalid_option_exception::declare();
}

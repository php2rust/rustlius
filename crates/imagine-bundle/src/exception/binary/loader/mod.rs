//! `liip/imagine-bundle/Exception/Binary/Loader`.
//!
//! Upstream: liip/imagine-bundle/Exception/Binary/Loader

pub mod not_loadable_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    not_loadable_exception::declare();
}

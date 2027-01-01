//! `liip/imagine-bundle/Exception/Config/Filter`.
//!
//! Upstream: liip/imagine-bundle/Exception/Config/Filter

pub mod not_found_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    not_found_exception::declare();
}

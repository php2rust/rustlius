//! `liip/imagine-bundle/Exception/Imagine/Cache/Resolver`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Cache/Resolver

pub mod not_resolvable_exception;
pub mod not_storable_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    not_resolvable_exception::declare();
    not_storable_exception::declare();
}

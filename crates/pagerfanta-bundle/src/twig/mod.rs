//! `babdev/pagerfanta-bundle src/Twig`.
//!
//! Upstream: babdev/pagerfanta-bundle src/Twig

pub mod undefined_callable_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    undefined_callable_handler::declare();
}

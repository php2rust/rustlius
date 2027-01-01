//! `symfony/webpack-encore-bundle src/Exception`.
//!
//! Upstream: symfony/webpack-encore-bundle src/Exception

pub mod entrypoint_not_found_exception;
pub mod undefined_build_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    entrypoint_not_found_exception::declare();
    undefined_build_exception::declare();
}

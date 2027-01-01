//! `league/flysystem src/UnixVisibility`.
//!
//! Upstream: league/flysystem src/UnixVisibility

pub mod portable_visibility_converter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    portable_visibility_converter::declare();
}

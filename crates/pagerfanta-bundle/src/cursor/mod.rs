//! `babdev/pagerfanta-bundle src/Cursor`.
//!
//! Upstream: babdev/pagerfanta-bundle src/Cursor

pub mod signed_cursor_encoder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    signed_cursor_encoder::declare();
}

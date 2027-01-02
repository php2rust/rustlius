//! `pagerfanta/pagerfanta lib/Core/Cursor`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/Cursor

pub mod base64_json_cursor_encoder;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod cursor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    base64_json_cursor_encoder::declare();
    cursor::declare();
}

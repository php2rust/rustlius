//! `pagerfanta/pagerfanta lib/Core/Position`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/Position

pub mod page_position;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    page_position::declare();
}

//! The models.

pub mod review;
pub mod reviewer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    review::declare();
    reviewer::declare();
}

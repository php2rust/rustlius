//! The models.

pub mod channel;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel::declare();
}

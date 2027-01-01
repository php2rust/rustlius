//! The models.

pub mod abstract_log_entry;
pub mod listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_log_entry::declare();
}

//! The models.

pub mod abstract_translation;
pub mod archivable;
pub mod resource_log_entry;
pub mod timestampable;
pub mod toggleable;
pub mod translatable;
pub mod translatable_interface;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    translatable_interface::declare();
    abstract_translation::declare();
    resource_log_entry::declare();
}

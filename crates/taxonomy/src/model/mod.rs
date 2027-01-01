//! The models.

pub mod taxon;
pub mod taxon_translation;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon::declare();
    taxon_translation::declare();
}

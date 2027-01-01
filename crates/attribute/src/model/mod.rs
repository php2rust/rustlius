//! The models.

pub mod attribute;
pub mod attribute_translation;
pub mod attribute_value;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute::declare();
    attribute_translation::declare();
    attribute_value::declare();
}

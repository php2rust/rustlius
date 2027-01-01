//! The models.

pub mod inventory_unit;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    inventory_unit::declare();
}

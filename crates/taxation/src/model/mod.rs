//! The models.

pub mod tax_category;
pub mod tax_rate;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_category::declare();
    tax_rate::declare();
}

//! The models.

pub mod customer;
pub mod customer_group;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer::declare();
    customer_group::declare();
}

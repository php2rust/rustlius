//! `sylius/twig-hooks src/Bag`.
//!
//! Upstream: sylius/twig-hooks src/Bag

pub mod data_bag;
pub mod scalar_data_bag;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_bag::declare();
    scalar_data_bag::declare();
}

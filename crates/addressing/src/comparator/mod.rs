//! `sylius/sylius src/Sylius/Component/Addressing/Comparator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Comparator

pub mod address_comparator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_comparator::declare();
}

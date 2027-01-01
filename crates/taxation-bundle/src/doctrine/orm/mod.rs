//! `sylius/sylius src/Sylius/Bundle/TaxationBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxationBundle/Doctrine/ORM

pub mod tax_category_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_category_repository::declare();
}

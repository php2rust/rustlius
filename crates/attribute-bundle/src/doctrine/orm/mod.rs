//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM

pub mod attribute_repository;
pub mod attribute_translation_repository;
pub mod attribute_value_repository;
pub mod subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_repository::declare();
    attribute_translation_repository::declare();
    attribute_value_repository::declare();
    subscriber::declare();
}

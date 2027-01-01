//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM/Subscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM/Subscriber

pub mod load_metadata_subscriber;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    load_metadata_subscriber::declare();
}

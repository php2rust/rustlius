//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form

pub mod data_transformer;
pub mod event_subscriber;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    event_subscriber::declare();
    type_::declare();
}

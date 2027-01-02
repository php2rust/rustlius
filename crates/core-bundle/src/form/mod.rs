//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form

pub mod data_transformer;
pub mod event_subscriber;
pub mod extension;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    event_subscriber::declare();
    extension::declare();
    type_::declare();
}

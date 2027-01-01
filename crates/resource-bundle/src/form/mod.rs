//! `sylius/resource-bundle src/Bundle/Form`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form

pub mod data_transformer;
pub mod event_subscriber;
pub mod extension;
pub mod registry;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    event_subscriber::declare();
    extension::declare();
    registry::declare();
    type_::declare();
}

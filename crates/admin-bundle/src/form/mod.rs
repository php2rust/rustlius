//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form

pub mod data_transformer;
pub mod event_subscriber;
pub mod extension;
pub mod model;
pub mod request_password_reset_type;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    event_subscriber::declare();
    extension::declare();
    model::declare();
    request_password_reset_type::declare();
    type_::declare();
}

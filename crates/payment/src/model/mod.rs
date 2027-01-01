//! The models.

pub mod gateway_config;
pub mod payment;
pub mod payment_method;
pub mod payment_method_translation;
pub mod payment_request;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_config::declare();
    payment::declare();
    payment_method::declare();
    payment_method_translation::declare();
    payment_request::declare();
}

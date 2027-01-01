//! The models.

pub mod gateway_config;
pub mod payment_security_token;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_config::declare();
    payment_security_token::declare();
}

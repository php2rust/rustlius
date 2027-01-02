//! `payum/payum-bundle/Form/Type`.
//!
//! Upstream: payum/payum-bundle/Form/Type

pub mod credit_card_expiration_date_type;
pub mod credit_card_type;
pub mod gateway_choice_type;
pub mod gateway_config_type;
pub mod gateway_factories_choice_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    credit_card_expiration_date_type::declare();
    credit_card_type::declare();
    gateway_choice_type::declare();
    gateway_config_type::declare();
    gateway_factories_choice_type::declare();
}

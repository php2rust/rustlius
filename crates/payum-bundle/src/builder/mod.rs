//! `payum/payum-bundle/Builder`.
//!
//! Upstream: payum/payum-bundle/Builder

pub mod core_gateway_factory_builder;
pub mod gateway_factory_builder;
pub mod http_request_verifier_builder;
pub mod obtain_credit_card_action_builder;
pub mod token_factory_builder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    core_gateway_factory_builder::declare();
    gateway_factory_builder::declare();
    http_request_verifier_builder::declare();
    obtain_credit_card_action_builder::declare();
    token_factory_builder::declare();
}

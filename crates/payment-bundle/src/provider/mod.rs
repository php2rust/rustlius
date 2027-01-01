//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider

pub mod abstract_service_provider;
pub mod actions_http_response_provider;
pub mod composite_notify_payment_provider;
pub mod default_action_provider;
pub mod default_payload_provider;
pub mod gateway_factory_http_response_provider;
pub mod gateway_factory_name_provider;
pub mod notify_response_provider;
pub mod payment_request_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_service_provider::declare();
    actions_http_response_provider::declare();
    composite_notify_payment_provider::declare();
    default_action_provider::declare();
    default_payload_provider::declare();
    gateway_factory_http_response_provider::declare();
    gateway_factory_name_provider::declare();
    notify_response_provider::declare();
    payment_request_provider::declare();
}

//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type

pub mod gateway_config_type;
pub mod payment_gateway_choice_type;
pub mod payment_method_choice_type;
pub mod payment_method_translation_type;
pub mod payment_method_type;
pub mod payment_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_config_type::declare();
    payment_gateway_choice_type::declare();
    payment_method_choice_type::declare();
    payment_method_translation_type::declare();
    payment_method_type::declare();
    payment_type::declare();
}

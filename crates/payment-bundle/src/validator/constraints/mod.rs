//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints

pub mod gateway_factory_exists;
pub mod gateway_factory_exists_validator;
pub mod safe_gateway_config_values;
pub mod safe_gateway_config_values_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_factory_exists::declare();
    gateway_factory_exists_validator::declare();
    safe_gateway_config_values::declare();
    safe_gateway_config_values_validator::declare();
}

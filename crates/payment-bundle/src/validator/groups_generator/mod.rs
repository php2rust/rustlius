//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/GroupsGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/GroupsGenerator

pub mod gateway_config_groups_generator;
pub mod payment_method_groups_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_config_groups_generator::declare();
    payment_method_groups_generator::declare();
}

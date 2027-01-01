//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Generator

pub mod gateway_name_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_name_generator::declare();
}

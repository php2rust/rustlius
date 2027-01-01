//! `sylius/sylius src/Sylius/Component/Core/Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment

pub mod claimed_by_gateway_checker;
pub mod exception;
pub mod id_based_invoice_number_generator;
pub mod provider;
pub mod random_invoice_number_generator;
pub mod remover;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    exception::declare();
    id_based_invoice_number_generator::declare();
    provider::declare();
    random_invoice_number_generator::declare();
    remover::declare();
}

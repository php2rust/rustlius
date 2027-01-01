//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine/ORM

pub mod payment_method_repository;
pub mod payment_request_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_method_repository::declare();
    payment_request_repository::declare();
}

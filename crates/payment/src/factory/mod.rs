//! `sylius/sylius src/Sylius/Component/Payment/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Factory

pub mod payment_factory;
pub mod payment_request_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_factory::declare();
    payment_request_factory::declare();
}

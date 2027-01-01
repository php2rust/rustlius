//! `sylius/sylius src/Sylius/Component/Core/Distributor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Distributor

pub mod integer_distributor;
pub mod minimum_price_distributor;
pub mod proportional_integer_distributor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    integer_distributor::declare();
    minimum_price_distributor::declare();
    proportional_integer_distributor::declare();
}

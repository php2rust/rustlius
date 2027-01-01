//! `sylius/sylius src/Sylius/Component/Core/Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Customer

pub mod customer_order_addresses_saver;
pub mod customer_unique_address_adder;
pub mod statistics;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_order_addresses_saver::declare();
    customer_unique_address_adder::declare();
    statistics::declare();
}

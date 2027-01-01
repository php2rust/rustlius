//! `sylius/sylius src/Sylius/Component/Core/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Exception

pub mod action_based_price_calculator_not_found_exception;
pub mod customer_not_found_exception;
pub mod handle_exception;
pub mod missing_channel_configuration_exception;
pub mod resource_delete_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action_based_price_calculator_not_found_exception::declare();
    customer_not_found_exception::declare();
    handle_exception::declare();
    missing_channel_configuration_exception::declare();
    resource_delete_exception::declare();
}

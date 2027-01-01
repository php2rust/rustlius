//! The registry of services of the shop.
//!
//! Upstream: sylius/registry src

pub mod existing_service_exception;
pub mod non_existing_service_exception;
pub mod prioritized_service_registry;
pub mod service_registry;

/// Registers the classes of the package.
pub fn declare() {
    existing_service_exception::declare();
    non_existing_service_exception::declare();
    prioritized_service_registry::declare();
    service_registry::declare();
}

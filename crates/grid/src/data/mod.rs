//! `sylius/grid src/Component/Data`.
//!
//! Upstream: sylius/grid src/Component/Data

pub mod data_provider;
pub mod data_source_provider;
pub mod provider;
pub mod unsupported_driver_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_provider::declare();
    data_source_provider::declare();
    provider::declare();
    unsupported_driver_exception::declare();
}

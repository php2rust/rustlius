//! `payum/core Payum/Core/Extension`.
//!
//! Upstream: payum/core Payum/Core/Extension

pub mod context;
pub mod endless_cycle_detector_extension;
pub mod extension_collection;
pub mod generic_token_factory_extension;
pub mod storage_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
    endless_cycle_detector_extension::declare();
    extension_collection::declare();
    generic_token_factory_extension::declare();
    storage_extension::declare();
}

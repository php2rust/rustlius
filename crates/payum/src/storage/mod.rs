//! `payum/core Payum/Core/Storage`.
//!
//! Upstream: payum/core Payum/Core/Storage

pub mod abstract_storage;
pub mod crypto_storage_decorator;
pub mod filesystem_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_storage::declare();
    crypto_storage_decorator::declare();
    filesystem_storage::declare();
}

//! `sylius/resource-bundle src/Bundle/Storage`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Storage

pub mod cookie_storage;
pub mod session_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cookie_storage::declare();
    session_storage::declare();
}

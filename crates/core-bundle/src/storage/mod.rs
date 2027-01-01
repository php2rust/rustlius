//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Storage`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Storage

pub mod cart_session_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_session_storage::declare();
}

//! `payum/core Payum/Core/Bridge/Doctrine/Storage`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Doctrine/Storage

pub mod doctrine_storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    doctrine_storage::declare();
}

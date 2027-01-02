//! `payum/core Payum/Core/Bridge/Doctrine`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Doctrine

pub mod storage;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    storage::declare();
}

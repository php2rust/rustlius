//! `payum/core Payum/Core/Bridge/Symfony`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Symfony

pub mod reply;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    reply::declare();
}

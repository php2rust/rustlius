//! `payum/core Payum/Core/Exception/Http`.
//!
//! Upstream: payum/core Payum/Core/Exception/Http

pub mod http_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http_exception::declare();
}

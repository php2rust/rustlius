//! `payum/core Payum/Core/Exception`.
//!
//! Upstream: payum/core Payum/Core/Exception

pub mod logic_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    logic_exception::declare();
}

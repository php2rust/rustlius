//! `payum/payum-bundle/Validator`.
//!
//! Upstream: payum/payum-bundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}

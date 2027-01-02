//! `payum/payum-bundle/Form`.
//!
//! Upstream: payum/payum-bundle/Form

pub mod extension;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    extension::declare();
    type_::declare();
}

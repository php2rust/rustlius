//! `payum/payum-bundle/Form/Extension`.
//!
//! Upstream: payum/payum-bundle/Form/Extension

pub mod gateway_factories_choice_type_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    gateway_factories_choice_type_extension::declare();
}

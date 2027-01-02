//! `payum/core Payum/Core/ISO4217`.
//!
//! Upstream: payum/core Payum/Core/ISO4217

pub mod currency;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency::declare();
}

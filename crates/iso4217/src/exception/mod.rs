//! `alcohol/iso4217/ISO4217/Exception`.
//!
//! Upstream: alcohol/iso4217/ISO4217/Exception

pub mod domain_exception;
pub mod out_of_bounds_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    domain_exception::declare();
    out_of_bounds_exception::declare();
}

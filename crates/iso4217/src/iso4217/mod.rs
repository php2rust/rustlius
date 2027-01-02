//! `alcohol/iso4217/`.
//!
//! Upstream: alcohol/iso4217/

pub mod exception;
pub mod iso4217;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    exception::declare();
    iso4217::declare();
}

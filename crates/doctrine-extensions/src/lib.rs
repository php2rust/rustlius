//! Extensions of Doctrine: loggable.
//!
//! Upstream: gedmo/doctrine-extensions

pub mod loggable;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        loggable::declare();
    });
}

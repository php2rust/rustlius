//! Port of alcohol/iso4217: the list of the currencies.
//!
//! Upstream: alcohol/iso4217

pub mod exception;
pub mod iso4217;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package.
pub fn declare() {
    DECLARED.call_once(|| {
        exception::declare();
        iso4217::declare();
    });
}

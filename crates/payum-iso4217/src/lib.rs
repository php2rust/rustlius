//! Port of payum/iso4217: the list of the currencies that Payum had before alcohol/iso4217.
//!
//! Upstream: payum/iso4217

pub mod currency;
pub mod iso4217;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package.
pub fn declare() {
    DECLARED.call_once(|| {
        currency::declare();
        iso4217::declare();
    });
}

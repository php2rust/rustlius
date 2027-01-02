//! Port of payum/offline: a payment that the shop confirms by hand.
//!
//! Upstream: payum/offline

pub mod action;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package.
pub fn declare() {
    DECLARED.call_once(|| {
        payum::declare();
        action::declare();
    });
}

//! Port of payum/offline: a payment that the shop confirms by hand.
//!
//! Upstream: payum/offline

pub mod action;
pub mod constants;
pub mod offline_gateway_factory;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package.
pub fn declare() {
    DECLARED.call_once(|| {
        payum::declare();
        constants::declare();
        action::declare();
        offline_gateway_factory::declare();
    });
}

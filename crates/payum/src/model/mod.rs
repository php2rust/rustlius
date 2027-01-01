//! The models of Payum.
//!
//! Upstream: payum/core Payum/Core/Model

pub mod array_object;
pub mod bank_account;
pub mod gateway_config;
pub mod payment;
pub mod payout;
pub mod token;

/// Registers the classes.
pub fn declare() {
    array_object::declare();
    bank_account::declare();
    gateway_config::declare();
    payment::declare();
    payout::declare();
    token::declare();
}

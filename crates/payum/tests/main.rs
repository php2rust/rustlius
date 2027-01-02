//! Compares the port of payum/core with results recorded from PHP.
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "a wrong record stops the test")]

mod core;
mod currencies;
mod uris;

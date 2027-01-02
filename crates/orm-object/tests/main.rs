//! The tests of the crate, in one program.
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "a wrong result must stop the test")]

mod metadata;
mod reflection;
mod schema;

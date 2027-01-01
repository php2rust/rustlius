//! `liip/imagine-bundle/Exception`.
//!
//! Upstream: liip/imagine-bundle/Exception

pub mod binary;
pub mod config;
pub mod imagine;
pub mod invalid_argument_exception;
pub mod logic_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    binary::declare();
    config::declare();
    imagine::declare();
    invalid_argument_exception::declare();
    logic_exception::declare();
}

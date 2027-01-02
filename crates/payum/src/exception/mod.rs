//! `payum/core Payum/Core/Exception`.
//!
//! Upstream: payum/core Payum/Core/Exception

pub mod http;
pub mod invalid_argument_exception;
pub mod logic_exception;
pub mod request_not_supported_exception;
pub mod runtime_exception;
pub mod unsupported_api_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    http::declare();
    invalid_argument_exception::declare();
    logic_exception::declare();
    request_not_supported_exception::declare();
    runtime_exception::declare();
    unsupported_api_exception::declare();
}

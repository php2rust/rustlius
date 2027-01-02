//! `payum/core Payum/Core/Bridge/Psr/Log`.
//!
//! Upstream: payum/core Payum/Core/Bridge/Psr/Log

pub mod log_executed_actions_extension;
pub mod logger_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    log_executed_actions_extension::declare();
    logger_extension::declare();
}

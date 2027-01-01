//! `sylius/sylius src/Sylius/Abstraction/StateMachine/src/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/Exception

pub mod state_machine_execution_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    state_machine_execution_exception::declare();
}

//! `sylius/resource/StateMachine`.
//!
//! Upstream: sylius/resource/StateMachine

pub mod operation_state_machine;
pub mod state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operation_state_machine::declare();
    state::declare();
}

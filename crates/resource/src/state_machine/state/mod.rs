//! `sylius/resource/StateMachine/State`.
//!
//! Upstream: sylius/resource/StateMachine/State

pub mod apply_state_machine_transition_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_state_machine_transition_processor::declare();
}

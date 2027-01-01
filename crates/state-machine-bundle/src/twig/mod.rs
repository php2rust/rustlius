//! `sylius/sylius src/Sylius/Abstraction/StateMachine/src/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/Twig

pub mod state_machine_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    state_machine_extension::declare();
}

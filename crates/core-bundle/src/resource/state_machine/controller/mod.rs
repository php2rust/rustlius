//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Resource/StateMachine/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resource/StateMachine/Controller

pub mod composite_state_machine;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_state_machine::declare();
}

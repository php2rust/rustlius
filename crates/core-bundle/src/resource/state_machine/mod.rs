//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Resource/StateMachine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resource/StateMachine

pub mod controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    controller::declare();
}

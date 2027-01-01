//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Resource`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resource

pub mod state_machine;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    state_machine::declare();
}

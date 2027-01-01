//! `sylius/resource/Symfony/Workflow`.
//!
//! Upstream: sylius/resource/Symfony/Workflow

pub mod operation_state_machine;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operation_state_machine::declare();
}

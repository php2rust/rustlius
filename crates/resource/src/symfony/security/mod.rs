//! `sylius/resource/Symfony/Security`.
//!
//! Upstream: sylius/resource/Symfony/Security

pub mod operation_access_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operation_access_checker::declare();
}

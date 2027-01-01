//! `sylius/sylius src/Sylius/Component/Core/Taxation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation

pub mod applicator;
pub mod exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    applicator::declare();
    exception::declare();
}

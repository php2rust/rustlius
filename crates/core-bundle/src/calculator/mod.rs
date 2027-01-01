//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Calculator

pub mod delay_stamp_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    delay_stamp_calculator::declare();
}

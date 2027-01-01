//! `sylius/sylius src/Sylius/Component/User/Security`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security

pub mod checker;
pub mod generator;
pub mod password_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checker::declare();
    generator::declare();
    password_updater::declare();
}

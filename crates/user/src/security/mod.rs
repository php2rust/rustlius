//! `sylius/sylius src/Sylius/Component/User/Security`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security

pub mod password_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    password_updater::declare();
}

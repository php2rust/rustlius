//! `sylius/sylius src/Sylius/Component/User/Security/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/Generator

pub mod unique_token_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unique_token_generator::declare();
}

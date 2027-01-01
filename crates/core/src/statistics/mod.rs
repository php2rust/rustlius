//! `sylius/sylius src/Sylius/Component/Core/Statistics`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics

pub mod provider;
pub mod registry;
pub mod value_object;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    provider::declare();
    registry::declare();
    value_object::declare();
}

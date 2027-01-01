//! `sylius/sylius src/Sylius/Component/Core/Statistics/ValueObject`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/ValueObject

pub mod business_activity_summary;
pub mod statistics;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    business_activity_summary::declare();
    statistics::declare();
}

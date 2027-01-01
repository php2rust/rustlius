//! `sylius/sylius src/Sylius/Component/Addressing/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Checker

pub mod country_provinces_deletion_checker;
pub mod zone_deletion_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    country_provinces_deletion_checker::declare();
    zone_deletion_checker::declare();
}

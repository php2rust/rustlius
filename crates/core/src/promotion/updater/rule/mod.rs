//! `sylius/sylius src/Sylius/Component/Core/Promotion/Updater/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Updater/Rule

pub mod has_taxon_rule_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    has_taxon_rule_updater::declare();
}

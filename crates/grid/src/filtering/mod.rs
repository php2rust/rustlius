//! `sylius/grid src/Component/Filtering`.
//!
//! Upstream: sylius/grid src/Component/Filtering

pub mod filters_applicator;
pub mod filters_criteria_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filters_applicator::declare();
    filters_criteria_resolver::declare();
}

//! `sylius/resource-bundle src/Bundle/Validator/Constraints`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Validator/Constraints

pub mod disabled;
pub mod enabled;
pub mod unique_within_collection_constraint;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    disabled::declare();
    enabled::declare();
    unique_within_collection_constraint::declare();
}

//! `sylius/resource-bundle src/Bundle/Validator`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Validator

pub mod constraints;
pub mod disabled_validator;
pub mod enabled_validator;
pub mod unique_within_collection_constraint_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
    disabled_validator::declare();
    enabled_validator::declare();
    unique_within_collection_constraint_validator::declare();
}

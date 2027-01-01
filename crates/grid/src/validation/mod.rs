//! `sylius/grid src/Component/Validation`.
//!
//! Upstream: sylius/grid src/Component/Validation

pub mod field_validator;
pub mod sorting_parameters_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    field_validator::declare();
    sorting_parameters_validator::declare();
}

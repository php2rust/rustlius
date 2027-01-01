//! `sylius/grid src/Component/FieldTypes`.
//!
//! Upstream: sylius/grid src/Component/FieldTypes

pub mod callable_field_type;
pub mod datetime_field_type;
pub mod enum_field_type;
pub mod string_field_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    callable_field_type::declare();
    datetime_field_type::declare();
    enum_field_type::declare();
    string_field_type::declare();
}

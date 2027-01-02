//! Port of symfonycasts/dynamic-forms: form fields that depend on the
//! values of other fields.
//!
//! Upstream: symfonycasts/dynamic-forms src

pub mod dependent_field;
pub mod dependent_field_config;
pub mod dynamic_form_builder;

/// Registers the classes.
pub fn declare() {
    dependent_field::declare();
    dependent_field_config::declare();
    dynamic_form_builder::declare();
}

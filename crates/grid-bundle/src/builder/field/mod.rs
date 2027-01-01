//! `sylius/grid-bundle src/Bundle/Builder/Field`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Builder/Field

pub mod callable_field;
pub mod date_time_field;
pub mod enum_field;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod field;
pub mod string_field;
pub mod twig_field;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    callable_field::declare();
    date_time_field::declare();
    enum_field::declare();
    field::declare();
    string_field::declare();
    twig_field::declare();
}

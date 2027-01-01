//! `sylius/grid-bundle src/Bundle/FieldTypes`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/FieldTypes

pub mod twig_field_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    twig_field_type::declare();
}

//! `sylius/resource-bundle src/Bundle/Doctrine/ORM/Form/Builder`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine/ORM/Form/Builder

pub mod default_form_builder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    default_form_builder::declare();
}

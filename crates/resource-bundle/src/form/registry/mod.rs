//! `sylius/resource-bundle src/Bundle/Form/Registry`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/Registry

pub mod form_type_registry;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_type_registry::declare();
}

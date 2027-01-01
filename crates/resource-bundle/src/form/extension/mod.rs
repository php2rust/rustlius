//! `sylius/resource-bundle src/Bundle/Form/Extension`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/Extension

pub mod collection_type_extension;
pub mod http_foundation;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    collection_type_extension::declare();
    http_foundation::declare();
}

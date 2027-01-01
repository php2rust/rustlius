//! `sylius/resource/Metadata/Extractor`.
//!
//! Upstream: sylius/resource/Metadata/Extractor

pub mod abstract_resource_extractor;
pub mod php_file_resource_extractor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_resource_extractor::declare();
    php_file_resource_extractor::declare();
}

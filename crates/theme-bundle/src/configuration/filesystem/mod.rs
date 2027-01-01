//! `sylius/theme-bundle src/Configuration/Filesystem`.
//!
//! Upstream: sylius/theme-bundle src/Configuration/Filesystem

pub mod filesystem_configuration_provider;
pub mod filesystem_configuration_source_factory;
pub mod json_file_configuration_loader;
pub mod processing_configuration_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    filesystem_configuration_provider::declare();
    filesystem_configuration_source_factory::declare();
    json_file_configuration_loader::declare();
    processing_configuration_loader::declare();
}

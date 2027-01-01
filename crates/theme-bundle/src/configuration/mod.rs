//! `sylius/theme-bundle src/Configuration`.
//!
//! Upstream: sylius/theme-bundle src/Configuration

pub mod composite_configuration_provider;
pub mod filesystem;
pub mod symfony_configuration_processor;
pub mod test;
pub mod theme_configuration;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_configuration_provider::declare();
    filesystem::declare();
    test::declare();
    symfony_configuration_processor::declare();
    theme_configuration::declare();
}

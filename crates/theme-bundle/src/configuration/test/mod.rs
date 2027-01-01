//! `sylius/theme-bundle src/Configuration/Test`.
//!
//! Upstream: sylius/theme-bundle src/Configuration/Test

pub mod test_configuration_provider;
pub mod test_configuration_source_factory;
pub mod test_theme_configuration_manager;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    test_configuration_provider::declare();
    test_configuration_source_factory::declare();
    test_theme_configuration_manager::declare();
}

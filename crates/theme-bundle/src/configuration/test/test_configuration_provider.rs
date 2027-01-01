//! `TestConfigurationProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Test/TestConfigurationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProviderInterface"])
        .property("private TestThemeConfigurationManagerInterface $testThemeConfigurationManager")
        .setter(
            "__construct(TestThemeConfigurationManagerInterface $testThemeConfigurationManager)",
            "testThemeConfigurationManager",
        )
        .method("getConfigurations(): array", get_configurations)
        .register();
}

/// `getConfigurations()`.
fn get_configurations(this: &Value, _: &[Value]) -> Outcome {
    this.get("testThemeConfigurationManager")?
        .call("findAll", &[])
}

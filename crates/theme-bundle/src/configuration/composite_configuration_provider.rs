//! `CompositeConfigurationProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/CompositeConfigurationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Configuration\CompositeConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProviderInterface"])
        .property("private array $configurationProviders")
        .setter(
            "__construct(array $configurationProviders)",
            "configurationProviders",
        )
        .method("getConfigurations(): array", get_configurations)
        .register();
}

/// `getConfigurations()`.
fn get_configurations(this: &Value, _: &[Value]) -> Outcome {
    let mut configurations = Value::from(PhpArray::new());
    for (_, configuration_provider) in this.get("configurationProviders")?.pairs()? {
        configurations = php::array_merge(&[
            &configurations,
            &configuration_provider.call("getConfigurations", &[])?,
        ])?;
    }
    Ok(configurations)
}

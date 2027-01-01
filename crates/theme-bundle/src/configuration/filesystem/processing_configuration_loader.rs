//! `ProcessingConfigurationLoader`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Filesystem/ProcessingConfigurationLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\ProcessingConfigurationLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\ConfigurationLoaderInterface",
        ])
        .import(&[r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProcessorInterface"])
        .property("private ConfigurationLoaderInterface $decoratedLoader")
        .property("private ConfigurationProcessorInterface $configurationProcessor")
        .method(
            "__construct(\
                 ConfigurationLoaderInterface $decoratedLoader, ConfigurationProcessorInterface \
                 $configurationProcessor)",
            constructor,
        )
        .method("load(string $identifier): array", load)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let decorated_loader = &args[0];
    let configuration_processor = &args[1];
    this.set("decoratedLoader", decorated_loader.clone())?;
    this.set("configurationProcessor", configuration_processor.clone())?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let raw_configuration = this.get("decoratedLoader")?.call("load", &[identifier])?;
    let mut configurations = Value::from(php_array![raw_configuration.clone()]);
    if raw_configuration
        .item(&Value::from("extra"))?
        .has_item(&Value::from("sylius-theme"))?
    {
        php::assign(
            &mut configurations,
            &[None],
            raw_configuration
                .item(&Value::from("extra"))?
                .item(&Value::from("sylius-theme"))?,
        )?;
    }
    this.get("configurationProcessor")?
        .call("process", &[&configurations])
}

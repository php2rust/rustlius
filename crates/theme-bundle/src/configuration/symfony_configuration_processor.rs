//! `SymfonyConfigurationProcessor`: checks the configuration of a theme
//! with the Config component.
//!
//! Upstream: sylius/theme-bundle src/Configuration/SymfonyConfigurationProcessor.php

use php_class::prelude::*;
use symfony_config::Error;
use symfony_config::definition::Processor;

use super::theme_configuration;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Configuration\SymfonyConfigurationProcessor";

/// The processor of the Config component, which the container gives.
const PROCESSOR: &str = r"Symfony\Component\Config\Definition\Processor";

/// Registers the class.
pub fn declare() {
    Class::new(PROCESSOR).register();
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProcessorInterface"])
        .method(
            "__construct(ConfigurationInterface $configuration, Processor $processor)",
            |_, _| Ok(Value::Null),
        )
        .method("process(array $configs): array", process)
        .register();
}

/// `process()`.
fn process(_: &Value, args: &[Value]) -> Outcome {
    let configs = args[0].as_array().cloned().unwrap_or_default();
    let processed = theme_configuration::tree()
        .and_then(|tree| tree.build_tree())
        .and_then(|tree| Processor::new().process(&tree, &configs))
        .map_err(|error| thrown(&error))?;
    Ok(processed.into())
}

fn thrown(error: &Error) -> Thrown {
    Thrown::new(error.class().name(), error.get_message(), error.get_code())
}

//! `TestConfigurationSourceFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Test/TestConfigurationSourceFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestConfigurationSourceFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationSourceFactoryInterface",
        ])
        .import(&[
            r"Symfony\Component\Config\Definition\Builder\ArrayNodeDefinition",
            r"Symfony\Component\DependencyInjection\ContainerBuilder",
            r"Symfony\Component\DependencyInjection\Definition",
        ])
        .method(
            "buildConfiguration(ArrayNodeDefinition $node): void",
            build_configuration,
        )
        .method(
            "initializeSource(ContainerBuilder $container, array $config): Definition",
            initialize_source,
        )
        .method("getName(): string", get_name)
        .register();
}

/// `buildConfiguration()`.
fn build_configuration(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `initializeSource()`.
fn initialize_source(_: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    container.call("setDefinition", &[&Value::from(r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestThemeConfigurationManagerInterface"), &construct(r"Symfony\Component\DependencyInjection\Definition", &[&Value::from(r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestThemeConfigurationManager"), &Value::from(php_array![construct(r"Symfony\Component\DependencyInjection\Reference", &[&Value::from(r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProcessorInterface")])?, construct(r"Symfony\Component\DependencyInjection\Parameter", &[&Value::from("kernel.cache_dir")])?])])?])?.call("setPublic", &[&Value::from(true)])?;
    construct(r"Symfony\Component\DependencyInjection\Definition", &[&Value::from(r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestConfigurationProvider"), &Value::from(php_array![construct(r"Symfony\Component\DependencyInjection\Reference", &[&Value::from(r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestThemeConfigurationManagerInterface")])?])])?.call("setPublic", &[&Value::from(true)])
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("test".into())
}

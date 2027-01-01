//! Where the themes come from.
//!
//! Upstream: sylius/theme-bundle
//! src/Configuration/Filesystem/FilesystemConfigurationSourceFactory.php
//! and src/Configuration/Test/TestConfigurationSourceFactory.php

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::reference::Parameter;

/// `resolveConfigurationSources()`.
pub fn add(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let mut providers = Vec::new();
    let files = config::array(config, "filesystem");
    if config::truthy(&files, "enabled") {
        providers.push(Value::from(file_source(&files)));
    }
    if config::truthy(&config::array(config, "test"), "enabled") {
        providers.push(Value::from(test_source(container)?));
    }
    container
        .get_definition(
            "Sylius\\Bundle\\ThemeBundle\\Configuration\\ConfigurationProviderInterface",
        )?
        .replace_argument(0, PhpArray::list(providers))?;
    Ok(())
}

fn definition(class: &str, arguments: PhpArray) -> Definition {
    let class = format!("Sylius\\Bundle\\ThemeBundle\\{class}");
    Definition::new(Some(class.as_str()), arguments)
}

fn service(class: &str) -> Value {
    reference(format!("Sylius\\Bundle\\ThemeBundle\\{class}"))
}

/// The directories with themes.
fn file_source(config: &PhpArray) -> Definition {
    let locator = definition(
        "Locator\\RecursiveFileLocator",
        php_array![
            service("Factory\\FinderFactoryInterface"),
            config::get(config, "directories").clone(),
            config::get(config, "scan_depth").clone(),
        ],
    );
    let json = definition(
        "Configuration\\Filesystem\\JsonFileConfigurationLoader",
        php_array![service("Filesystem\\FilesystemInterface")],
    );
    let loader = definition(
        "Configuration\\Filesystem\\ProcessingConfigurationLoader",
        php_array![
            json,
            service("Configuration\\ConfigurationProcessorInterface"),
        ],
    );
    definition(
        "Configuration\\Filesystem\\FilesystemConfigurationProvider",
        php_array![locator, loader, config::get(config, "filename").clone()],
    )
}

/// Themes that a test makes.
fn test_source(container: &mut ContainerBuilder) -> Result<Definition> {
    const MANAGER: &str = "Configuration\\Test\\TestThemeConfigurationManagerInterface";
    let manager = definition(
        "Configuration\\Test\\TestThemeConfigurationManager",
        php_array![
            service("Configuration\\ConfigurationProcessorInterface"),
            Value::from(Parameter::new("kernel.cache_dir")),
        ],
    );
    container
        .set_definition(&format!("Sylius\\Bundle\\ThemeBundle\\{MANAGER}"), manager)?
        .set_public(true);
    let provider = definition(
        "Configuration\\Test\\TestConfigurationProvider",
        php_array![service(MANAGER)],
    );
    provider.set_public(true);
    Ok(provider)
}

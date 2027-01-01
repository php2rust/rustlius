//! `FilesystemConfigurationProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Filesystem/FilesystemConfigurationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\FilesystemConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProviderInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Locator\FileLocatorInterface"])
        .property("private FileLocatorInterface $fileLocator")
        .property("private ConfigurationLoaderInterface $loader")
        .property("private string $configurationFilename")
        .method(
            "__construct(\
                 FileLocatorInterface $fileLocator, ConfigurationLoaderInterface $loader, \
                 $configurationFilename)",
            constructor,
        )
        .method("getConfigurations(): array", get_configurations)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let file_locator = &args[0];
    let loader = &args[1];
    let configuration_filename = &args[2];
    this.set("fileLocator", file_locator.clone())?;
    this.set("loader", loader.clone())?;
    this.set("configurationFilename", configuration_filename.clone())?;
    Ok(Value::Null)
}

/// `getConfigurations()`.
fn get_configurations(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        php::array_map(&[
            &Value::from(php_array![this.get("loader")?, "load"]),
            &this
                .get("fileLocator")?
                .call("locateFilesNamed", &[&this.get("configurationFilename")?])?,
        ])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {
            return Ok(Value::from(PhpArray::new()));
        }
        Err(thrown) => return Err(thrown),
    }
}

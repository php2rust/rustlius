//! `JsonFileConfigurationLoader`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Filesystem/JsonFileConfigurationLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\JsonFileConfigurationLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\ConfigurationLoaderInterface",
        ])
        .import(&[r"Sylius\Bundle\ThemeBundle\Filesystem\FilesystemInterface"])
        .property("private FilesystemInterface $filesystem")
        .setter("__construct(FilesystemInterface $filesystem)", "filesystem")
        .method("load(string $identifier): array", load)
        .method(
            "private assertFileExists(string $path): void",
            assert_file_exists,
        )
        .register();
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    this.call("assertFileExists", &[identifier])?;
    let contents = this
        .get("filesystem")?
        .call("getFileContents", &[identifier])?;
    php::array_merge(&[
        &Value::from(php_array!["path" => php::dirname(&[identifier])?]),
        &php::json_decode(&[&contents, &Value::from(true)])?,
    ])
}

/// `assertFileExists()`.
fn assert_file_exists(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    if !this.get("filesystem")?.call("exists", &[path])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Given file \"%s\" does not exist!"),
                path,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

//! `TestThemeConfigurationManager`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Test/TestThemeConfigurationManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestThemeConfigurationManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\Test\TestThemeConfigurationManagerInterface",
        ])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProcessorInterface",
            r"Symfony\Component\Filesystem\Filesystem",
        ])
        .property("private ConfigurationProcessorInterface $configurationProcessor")
        .property("private Filesystem $filesystem")
        .property("private string $configurationsFile")
        .method(
            "__construct(\
                 ConfigurationProcessorInterface $configurationProcessor, string $cacheDir)",
            constructor,
        )
        .method("findAll(): array", find_all)
        .method("add(array $configuration): void", add)
        .method("remove(string $themeName): void", remove)
        .method("clear(): void", clear)
        .method("private load(): array", load)
        .method("private save(array $configurations): void", save)
        .method("private initializeIfNeeded(): void", initialize_if_needed)
        .method("private initialize(): void", initialize)
        .method(
            "private initializeTheme(string $themeName): void",
            initialize_theme,
        )
        .method("private clearTheme(string $themeName): void", clear_theme)
        .method(
            "private getThemeDirectory(string $themeName): string",
            get_theme_directory,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let configuration_processor = &args[0];
    let cache_dir = &args[1];
    this.set("configurationProcessor", configuration_processor.clone())?;
    this.set(
        "filesystem",
        construct(r"Symfony\Component\Filesystem\Filesystem", &[])?,
    )?;
    this.set(
        "configurationsFile",
        php::concat(&[
            &php::rtrim(&[cache_dir, &Value::from("/")])?,
            &Value::from("/_test_themes/data.serialized"),
        ])?,
    )?;
    Ok(Value::Null)
}

/// `findAll()`.
fn find_all(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeIfNeeded", &[])?;
    this.call("load", &[])
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let mut configuration = args[0].clone();
    this.call("initializeIfNeeded", &[])?;
    configuration = this.get("configurationProcessor")?.call(
        "process",
        &[&Value::from(php_array![configuration.clone()])],
    )?;
    {
        let value = this.call(
            "getThemeDirectory",
            &[&configuration.item(&Value::from("name"))?],
        )?;
        php::assign(&mut configuration, &[Some("path".into())], value)?;
    }
    this.call(
        "initializeTheme",
        &[&configuration.item(&Value::from("name"))?],
    )?;
    let mut configurations = this.call("load", &[])?;
    php::assign(&mut configurations, &[None], configuration.clone())?;
    this.call("save", &[&configurations])?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let theme_name = &args[0];
    this.call("initializeIfNeeded", &[])?;
    this.call("clearTheme", &[theme_name])?;
    let mut configurations = this.call("load", &[])?;
    configurations = php::array_filter(&[&configurations, &{
        let theme_name = theme_name.clone();
        php::closure(move |args| {
            let configuration = &args[0];
            Ok(Value::from(
                configuration.has_item(&Value::from("name"))?
                    && !same(&configuration.item(&Value::from("name"))?, &theme_name),
            ))
        })
    }])?;
    this.call("save", &[&configurations])?;
    Ok(Value::Null)
}

/// `clear()`.
fn clear(this: &Value, _: &[Value]) -> Outcome {
    let configurations_directory = php::dirname(&[&this.get("configurationsFile")?])?;
    if this
        .get("filesystem")?
        .call("exists", &[&configurations_directory])?
        .is_truthy()
    {
        this.get("filesystem")?
            .call("remove", &[&configurations_directory])?;
    }
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, _: &[Value]) -> Outcome {
    php::unserialize(&[&php::strval(&php::file_get_contents(&[
        &this.get("configurationsFile")?
    ])?)?])
}

/// `save()`.
fn save(this: &Value, args: &[Value]) -> Outcome {
    let configurations = &args[0];
    php::file_put_contents(&[
        &this.get("configurationsFile")?,
        &php::serialize(&[configurations])?,
    ])?;
    Ok(Value::Null)
}

/// `initializeIfNeeded()`.
fn initialize_if_needed(this: &Value, _: &[Value]) -> Outcome {
    if this
        .get("filesystem")?
        .call("exists", &[&this.get("configurationsFile")?])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.call("initialize", &[])?;
    Ok(Value::Null)
}

/// `initialize()`.
fn initialize(this: &Value, _: &[Value]) -> Outcome {
    let configurations_directory = php::dirname(&[&this.get("configurationsFile")?])?;
    this.get("filesystem")?
        .call("mkdir", &[&configurations_directory])?;
    this.call("save", &[&Value::from(PhpArray::new())])?;
    Ok(Value::Null)
}

/// `initializeTheme()`.
fn initialize_theme(this: &Value, args: &[Value]) -> Outcome {
    let theme_name = &args[0];
    let theme_directory = this.call("getThemeDirectory", &[theme_name])?;
    this.get("filesystem")?.call("mkdir", &[&theme_directory])?;
    Ok(Value::Null)
}

/// `clearTheme()`.
fn clear_theme(this: &Value, args: &[Value]) -> Outcome {
    let theme_name = &args[0];
    let theme_directory = this.call("getThemeDirectory", &[theme_name])?;
    if !this
        .get("filesystem")?
        .call("exists", &[&theme_directory])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("filesystem")?
        .call("remove", &[&theme_directory])?;
    Ok(Value::Null)
}

/// `getThemeDirectory()`.
fn get_theme_directory(this: &Value, args: &[Value]) -> Outcome {
    let theme_name = &args[0];
    php::concat(&[
        &php::rtrim(&[
            &php::dirname(&[&this.get("configurationsFile")?])?,
            &Value::from("/"),
        ])?,
        &Value::from("/"),
        theme_name,
    ])
}

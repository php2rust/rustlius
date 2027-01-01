//! `SymfonyTranslatorResourceProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Provider/Resource/SymfonyTranslatorResourceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\SymfonyTranslatorResourceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\TranslatorResourceProviderInterface"])
.property("private array $resources = []")
.property("private array $resourcesLocales = []")
.property("private array $filepaths")
.setter("__construct(array $filepaths = [])", "filepaths")
.method("getResources(): array", get_resources)
.method("getResourcesLocales(): array", get_resources_locales)
.method("private initializeIfNeeded(): void", initialize_if_needed)
.register();
}

/// `getResources()`.
fn get_resources(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeIfNeeded", &[])?;
    this.get("resources")
}

/// `getResourcesLocales()`.
fn get_resources_locales(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeIfNeeded", &[])?;
    this.get("resourcesLocales")
}

/// `initializeIfNeeded()`.
fn initialize_if_needed(this: &Value, _: &[Value]) -> Outcome {
    for (_, filepath) in this.get("filepaths")?.pairs()? {
        let resource = construct(
            r"Sylius\Bundle\ThemeBundle\Translation\Resource\TranslationResource",
            &[&filepath],
        )?;
        this.assign_item("resources", &[None], resource.clone())?;
        this.assign_item(
            "resourcesLocales",
            &[None],
            resource.call("getLocale", &[])?,
        )?;
    }
    this.set(
        "resourcesLocales",
        php::array_unique(&[&this.get("resourcesLocales")?])?,
    )?;
    this.set("filepaths", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}

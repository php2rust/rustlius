//! `CompositeTranslatorResourceProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Provider/Resource/CompositeTranslatorResourceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\CompositeTranslatorResourceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\TranslatorResourceProviderInterface"])
.property("private array $resourceProviders")
.setter("__construct(array $resourceProviders = [])", "resourceProviders")
.method("getResources(): array", get_resources)
.method("getResourcesLocales(): array", get_resources_locales)
.register();
}

/// `getResources()`.
fn get_resources(this: &Value, _: &[Value]) -> Outcome {
    let mut resources = Value::from(PhpArray::new());
    for (_, resource_provider) in this.get("resourceProviders")?.pairs()? {
        resources = php::array_merge(&[&resources, &resource_provider.call("getResources", &[])?])?;
    }
    Ok(resources)
}

/// `getResourcesLocales()`.
fn get_resources_locales(this: &Value, _: &[Value]) -> Outcome {
    let mut resources_locales = Value::from(PhpArray::new());
    for (_, resource_provider) in this.get("resourceProviders")?.pairs()? {
        resources_locales = php::array_merge(&[
            &resources_locales,
            &resource_provider.call("getResourcesLocales", &[])?,
        ])?;
    }
    php::array_values(&[&php::array_unique(&[&resources_locales])?])
}

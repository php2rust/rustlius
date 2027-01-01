//! `TranslatableFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Factory/TranslatableFactory.php

use php_class::prelude::*;

use crate::exception::unexpected_type;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Factory\TranslatableFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Factory\TranslatableFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface"])
        .property("private FactoryInterface $factory")
        .property("private TranslationLocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 FactoryInterface $factory, TranslationLocaleProviderInterface \
                 $localeProvider)",
            constructor,
        )
        .method("createNew()", create_new)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let factory = &args[0];
    let locale_provider = &args[1];
    this.set("factory", factory.clone())?;
    this.set("localeProvider", locale_provider.clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    let resource = this.get("factory")?.call("createNew", &[])?;
    if !resource.is_a(r"Sylius\Resource\Model\TranslatableInterface") {
        return Err(unexpected_type(&[
            &resource,
            &Value::from(r"Sylius\Resource\Model\TranslatableInterface"),
        ])?);
    }
    resource.call(
        "setCurrentLocale",
        &[&this
            .get("localeProvider")?
            .call("getDefaultLocaleCode", &[])?],
    )?;
    resource.call(
        "setFallbackLocale",
        &[&this
            .get("localeProvider")?
            .call("getDefaultLocaleCode", &[])?],
    )?;
    Ok(resource)
}

//! `TranslationResource`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Resource/TranslationResource.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Translation\Resource\TranslationResource";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Translation\Resource\TranslationResourceInterface",
        ])
        .property("private string $name")
        .property("private string $locale")
        .property("private string $format")
        .property("private string $domain")
        .method("__construct(string $filepath)", constructor)
        .getter("getName(): string", "name")
        .getter("getLocale(): string", "locale")
        .getter("getFormat(): string", "format")
        .getter("getDomain(): string", "domain")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filepath = &args[0];
    this.set("name", filepath.clone())?;
    let parts = php::explode(&[
        &Value::from("."),
        &php::basename(&[filepath])?,
        &Value::from(3),
    ])?;
    if !same(&Value::from(3), &php::count(&[&parts])?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Could not create a translation resource with filepath \"%s\"."),
                filepath,
            ])?],
        )?);
    }
    this.set("domain", parts.item(&Value::from(0))?)?;
    this.set("locale", parts.item(&Value::from(1))?)?;
    this.set("format", parts.item(&Value::from(2))?)?;
    Ok(Value::Null)
}

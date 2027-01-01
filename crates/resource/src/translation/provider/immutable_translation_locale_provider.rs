//! `ImmutableTranslationLocaleProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Translation/Provider/ImmutableTranslationLocaleProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Translation\Provider\ImmutableTranslationLocaleProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface"])
        .property("private array $definedLocalesCodes")
        .property("private string $defaultLocaleCode")
        .method(
            "__construct(array $definedLocalesCodes, string $defaultLocaleCode)",
            constructor,
        )
        .getter("getDefinedLocalesCodes(): array", "definedLocalesCodes")
        .getter("getDefaultLocaleCode(): string", "defaultLocaleCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("definedLocalesCodes", args[0].clone())?;
    this.set("defaultLocaleCode", args[1].clone())?;
    Ok(Value::Null)
}

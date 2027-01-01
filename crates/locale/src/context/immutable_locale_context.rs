//! `ImmutableLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Context/ImmutableLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Context\ImmutableLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .property("private string $localeCode")
        .method("__construct(string $localeCode)", constructor)
        .getter("getLocaleCode(): string", "localeCode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeCode", args[0].clone())?;
    Ok(Value::Null)
}

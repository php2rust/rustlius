//! `CompositeLocaleContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Context/CompositeLocaleContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Locale\Context\CompositeLocaleContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Locale\Context\LocaleContextInterface"])
        .import(&[r"Laminas\Stdlib\PriorityQueue"])
        .property("private PriorityQueue $localeContexts")
        .method("__construct()", constructor)
        .method(
            "addContext(LocaleContextInterface $localeContext, int $priority = 0): void",
            add_context,
        )
        .method("getLocaleCode(): string", get_locale_code)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "localeContexts",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addContext()`.
fn add_context(this: &Value, args: &[Value]) -> Outcome {
    let locale_context = &args[0];
    let priority = &args[1];
    this.get("localeContexts")?
        .call("insert", &[locale_context, priority])?;
    Ok(Value::Null)
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, _: &[Value]) -> Outcome {
    let mut last_exception = Value::Null;
    for (_, locale_context) in this.get("localeContexts")?.pairs()? {
        match php::attempt(|| locale_context.call("getLocaleCode", &[])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Locale\Context\LocaleNotFoundException"],
                ) =>
            {
                let exception = php::caught(thrown);
                last_exception = exception;
            }
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Component\Locale\Context\LocaleNotFoundException",
        &[&Value::Null, &last_exception],
    )?)
}

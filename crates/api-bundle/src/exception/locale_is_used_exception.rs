//! `LocaleIsUsedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/LocaleIsUsedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\LocaleIsUsedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .import(&["Throwable"])
        .method(
            "__construct(string $localeCode, int $code = 0, ?Throwable $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let code = &args[1];
    let previous = &args[2];
    let message = php::sprintf(&[&Value::from("Locale \"%s\" is used."), locale_code])?;
    this.call_of("Exception", "__construct", &[&message, code, previous])?;
    Ok(Value::Null)
}

//! `OrderTotalHasChangedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/Exception/OrderTotalHasChangedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\Exception\OrderTotalHasChangedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'Order total has changed during checkout process.', int \
                 $code = 0, ?Throwable $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let code = &args[1];
    let previous = &args[2];
    this.call_of("Exception", "__construct", &[message, code, previous])?;
    Ok(Value::Null)
}

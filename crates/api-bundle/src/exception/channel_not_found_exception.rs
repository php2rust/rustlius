//! `ChannelNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/ChannelNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\ChannelNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'Channel not found.', ?Throwable $previous = null, int $code \
                 = 0)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous = &args[1];
    let code = &args[2];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
        "__construct",
        &[message, previous, code],
    )?;
    Ok(Value::Null)
}

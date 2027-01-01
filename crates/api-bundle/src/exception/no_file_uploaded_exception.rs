//! `NoFileUploadedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/NoFileUploadedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\NoFileUploadedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'No file was uploaded.', ?Throwable $previous = null, int \
                 $code = 0, array $headers = [])",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous = &args[1];
    let code = &args[2];
    let headers = &args[3];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
        "__construct",
        &[message, previous, code, headers],
    )?;
    Ok(Value::Null)
}

//! `ProductVariantUnprocessableException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/ProductVariantUnprocessableException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\ProductVariantUnprocessableException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException")
        .import(&["Throwable"])
        .method(
            "__construct(?Throwable $previous = null, int $code = 0, array $headers = [])",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let previous = &args[0];
    let code = &args[1];
    let headers = &args[2];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException",
        "__construct",
        &[
            &Value::from("Product variant could not be processed."),
            previous,
            code,
            headers,
        ],
    )?;
    Ok(Value::Null)
}

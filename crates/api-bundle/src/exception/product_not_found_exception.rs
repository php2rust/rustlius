//! `ProductNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/ProductNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\ProductNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\HttpException")
        .method("__construct(int $statusCode = 404)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let status_code = &args[0];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\HttpException",
        "__construct",
        &[status_code, &Value::from("Product not found.")],
    )?;
    Ok(Value::Null)
}

//! `PromotionNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/PromotionNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\PromotionNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $promotionCode, string $message = 'Promotion with the \"%s\" code not \
                 found.', ?Throwable $previous = null, int $code = 0, array $headers = [])",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let promotion_code = &args[0];
    let message = &args[1];
    let previous = &args[2];
    let code = &args[3];
    let headers = &args[4];
    this.call_of(
        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
        "__construct",
        &[
            &php::sprintf(&[message, promotion_code])?,
            previous,
            code,
            headers,
        ],
    )?;
    Ok(Value::Null)
}

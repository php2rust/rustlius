//! `UndefinedCallableHandler`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/Twig/UndefinedCallableHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\Twig\UndefinedCallableHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "onUndefinedFunction(string $name): bool",
            on_undefined_function,
        )
        .register();
}

/// `onUndefinedFunction()`.
fn on_undefined_function(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !php::in_array(&[
        name,
        &Value::from(php_array![
            "pagerfanta",
            "pagerfanta_page_url",
            "pagerfanta_position_url",
            "pagerfanta_encode_cursor"
        ]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Ok(Value::from(false));
    }
    Err(php::exception(
        r"Twig\Error\SyntaxError",
        &[&php::sprintf(&[
            &Value::from(
                "Unknown function \"%s\". Did you forget to run \"composer require \
                 pagerfanta/twig\"?",
            ),
            name,
        ])?],
    )?)
}

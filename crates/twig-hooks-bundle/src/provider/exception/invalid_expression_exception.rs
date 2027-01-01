//! `InvalidExpressionException`.
//!
//! Upstream: sylius/twig-hooks/src/Provider/Exception/InvalidExpressionException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Provider\Exception\InvalidExpressionException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("Exception").register();
}

/// The exception for an expression of a hookable that gives an error.
/// `kind` is `expression` or `condition`.
pub(crate) fn thrown(
    kind: &str,
    expression: &Value,
    hookable: &Value,
    cause: Thrown,
) -> Outcome<Thrown> {
    let cause = php::caught(cause);
    let format = format!(
        "Failed to evaluate the \"%s\" {kind} while rendering the \"%s\" hookable in the \"%s\" hook. Error: %s\"."
    );
    let message = php::sprintf(&[
        &Value::from(format.as_str()),
        expression,
        &hookable.get("name")?,
        &hookable.get("hookName")?,
        &cause.call("getMessage", &[])?,
    ])?;
    php::exception(CLASS, &[&message, &Value::from(0), &cause])
}

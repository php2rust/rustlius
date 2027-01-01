//! `CannotRemoveMenuTaxonException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/CannotRemoveMenuTaxonException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\CannotRemoveMenuTaxonException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("__construct(string $code)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("You cannot delete a menu taxon with code \"%s\" of any channel."),
            code,
        ])?],
    )?;
    Ok(Value::Null)
}

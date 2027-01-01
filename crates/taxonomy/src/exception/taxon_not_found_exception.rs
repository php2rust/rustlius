//! `TaxonNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Exception/TaxonNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxonomy\Exception\TaxonNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("static withCode(string $code): self", with_code)
        .register();
}

/// `withCode()`.
fn with_code(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    construct(
        r"Sylius\Component\Taxonomy\Exception\TaxonNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Taxon with code \"%s\" could not be found."),
            code,
        ])?],
    )
}

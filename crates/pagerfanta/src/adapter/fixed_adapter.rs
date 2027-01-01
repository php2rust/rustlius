//! `FixedAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/FixedAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\FixedAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private readonly int $nbResults")
        .property("private readonly iterable $results")
        .method(
            "__construct(int $nbResults, iterable $results)",
            constructor,
        )
        .getter("getNbResults(): int", "nbResults")
        .getter("getSlice(int $offset, int $length): iterable", "results")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("results", args[1].clone())?;
    let nb_results = &args[0];
    if ops::less(nb_results, &Value::from(0)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\NotValidResultCountException",
            &[&php::sprintf(&[
                &Value::from(
                    "The number of results for the \"%s\" constructor must be at least zero.",
                ),
                &php::class_of(this),
            ])?],
        )?);
    }
    this.set("nbResults", nb_results.clone())?;
    Ok(Value::Null)
}

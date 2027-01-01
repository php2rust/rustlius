//! `CallbackAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/CallbackAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\CallbackAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private $nbResultsCallable")
        .property("private $sliceCallable")
        .method(
            "__construct(callable $nbResultsCallable, callable $sliceCallable)",
            constructor,
        )
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let nb_results_callable = &args[0];
    let slice_callable = &args[1];
    this.set("nbResultsCallable", nb_results_callable.clone())?;
    this.set("sliceCallable", slice_callable.clone())?;
    Ok(Value::Null)
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    let callable = this.get("nbResultsCallable")?;
    let count = callable.run(&[])?;
    if ops::less(&count, &Value::from(0)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\NotValidResultCountException",
            &[&php::sprintf(&[
                &Value::from(
                    "The callable to calculate the number of results in \"%s()\" must return a \
                 number greater than or equal to zero.",
                ),
                &Value::from(r"Pagerfanta\Adapter\CallbackAdapter::getNbResults"),
            ])?],
        )?);
    }
    Ok(count)
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    let callable = this.get("sliceCallable")?;
    callable.run(&[offset, length])
}

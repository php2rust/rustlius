//! `ArrayAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/ArrayAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\ArrayAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private readonly array $array")
        .method("__construct(array $array)", constructor)
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("array", args[0].clone())?;
    Ok(Value::Null)
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    php::count(&[&this.get("array")?])
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    php::array_slice(&[&this.get("array")?, offset, length])
}

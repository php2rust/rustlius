//! `EmptyAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/EmptyAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\EmptyAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .register();
}

/// `getNbResults()`.
fn get_nb_results(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(0))
}

/// `getSlice()`.
fn get_slice(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(PhpArray::new()))
}

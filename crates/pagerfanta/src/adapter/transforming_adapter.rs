//! `TransformingAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/TransformingAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\TransformingAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private $transformer")
        .property("private readonly AdapterInterface $adapter")
        .method(
            "__construct(AdapterInterface $adapter, callable $transformer)",
            constructor,
        )
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adapter", args[0].clone())?;
    let transformer = &args[1];
    this.set("transformer", transformer.clone())?;
    Ok(Value::Null)
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    this.get("adapter")?.call("getNbResults", &[])
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    let transformer = this.get("transformer")?;
    let mut result = Vec::new();
    for (key, item) in this
        .get("adapter")?
        .call("getSlice", &[offset, length])?
        .pairs()?
    {
        result.push(transformer.run(&[&item, &key])?);
    }
    Ok(PhpArray::list(result).into())
}

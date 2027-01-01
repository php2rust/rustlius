//! `NullAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/NullAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\NullAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private readonly int $nbResults")
        .method("__construct(int $nbResults = 0)", constructor)
        .getter("getNbResults(): int", "nbResults")
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .method(
            "private calculateNullArrayLength(int $offset, int $length): int",
            calculate_null_array_length,
        )
        .method("private remainCount(int $offset): int", remain_count)
        .method(
            "private createNullArray(int $length): array",
            create_null_array,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("nbResults", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    if !ops::less(offset, &this.get("nbResults")?) {
        return Ok(Value::from(PhpArray::new()));
    }
    this.call(
        "createNullArray",
        &[&this.call("calculateNullArrayLength", &[offset, length])?],
    )
}

/// `calculateNullArrayLength()`.
fn calculate_null_array_length(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    let remain_count = this.call("remainCount", &[offset])?;
    if ops::less(&remain_count, length) {
        return Ok(remain_count);
    }
    Ok(length.clone())
}

/// `remainCount()`.
fn remain_count(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    php::max(&[&Value::from(0), &ops::sub(&this.get("nbResults")?, offset)?])
}

/// `createNullArray()`.
fn create_null_array(_: &Value, args: &[Value]) -> Outcome {
    let length = &args[0];
    php::array_fill(&[&Value::from(0), length, &Value::Null])
}

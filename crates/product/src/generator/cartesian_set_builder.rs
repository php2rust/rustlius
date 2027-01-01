//! `CartesianSetBuilder`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Generator/CartesianSetBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Generator\CartesianSetBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("build(array $setTuples)", build)
        .method(
            "private doBuild(array $setTuples, bool $isRecursiveStep): array",
            do_build,
        )
        .method(
            "private validateTuples(array $setTuples, int $countTuples): array",
            validate_tuples,
        )
        .method(
            "private getResult(\
                 bool $isRecursiveStep, mixed $k, array $keys, mixed $valueA, mixed $valueB): \
                 array",
            get_result,
        )
        .register();
}

/// `build()`.
fn build(this: &Value, args: &[Value]) -> Outcome {
    let set_tuples = &args[0];
    this.call("doBuild", &[set_tuples, &Value::from(false)])
}

/// `doBuild()`.
fn do_build(this: &Value, args: &[Value]) -> Outcome {
    let mut set_tuples = args[0].clone();
    let is_recursive_step = &args[1];
    let count_tuples = php::count(&[&set_tuples])?;
    if same(&Value::from(1), &count_tuples) {
        return php::reset(&[&set_tuples]);
    }
    set_tuples = this.call("validateTuples", &[&set_tuples, &count_tuples])?;
    let mut keys = php::array_keys(&[&set_tuples])?;
    let a = php::array_shift(&mut set_tuples, &[])?;
    let k = php::array_shift(&mut keys, &[])?;
    let b = this.call("doBuild", &[&set_tuples, &Value::from(true)])?;
    let mut result = Value::from(PhpArray::new());
    for (_, value_a) in a.pairs()? {
        if !value_a.is_truthy() {
            continue;
        }
        for (_, value_b) in b.pairs()? {
            php::assign(
                &mut result,
                &[None],
                this.call(
                    "getResult",
                    &[is_recursive_step, &k, &keys, &value_a, &value_b],
                )?,
            )?;
        }
    }
    Ok(result)
}

/// `validateTuples()`.
fn validate_tuples(_: &Value, args: &[Value]) -> Outcome {
    let set_tuples = &args[0];
    let count_tuples = &args[1];
    assert::not_eq(&[
        &Value::from(0),
        count_tuples,
        &Value::from("The set builder requires a single array of one or more array sets."),
    ])?;
    for (_, tuple) in set_tuples.pairs()? {
        assert::is_array(&[
            &tuple,
            &Value::from("The set builder requires a single array of one or more array sets."),
        ])?;
    }
    Ok(set_tuples.clone())
}

/// `getResult()`.
fn get_result(_: &Value, args: &[Value]) -> Outcome {
    let is_recursive_step = &args[0];
    let k = &args[1];
    let keys = &args[2];
    let value_a = &args[3];
    let value_b = &args[4];
    if is_recursive_step.is_truthy() {
        return php::array_merge(&[
            &Value::from(php_array![value_a.clone()]),
            &php::to_array(value_b)?,
        ]);
    }
    ops::add(
        &Value::from(php_array![php::key(k)? => value_a.clone()]),
        &php::array_combine(&[keys, &php::to_array(value_b)?])?,
    )
}

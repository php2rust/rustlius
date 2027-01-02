//! `ArrayObject`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Spl/ArrayObject.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Spl\ArrayObject";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("ArrayObject")
        .property("protected $input")
        .method(
            "__construct($input = [], $flags = 0, $iterator_class = 'ArrayIterator')",
            constructor,
        )
        .method("get($key, $default = null)", get)
        .method("getArray($key, $default = [])", get_array)
        .method("replace($input)", replace)
        .method("defaults($input)", defaults)
        .method(
            "validateNotEmpty($required, $throwOnInvalid = true)",
            validate_not_empty,
        )
        .method(
            "validatedKeysSet($required, $throwOnInvalid = true)",
            validated_keys_set,
        )
        .method("offsetSet($index, $value)", offset_set)
        .method("offsetUnset($index)", offset_unset)
        .method("offsetGet($index)", offset_get)
        .method("toUnsafeArray()", to_unsafe_array)
        .method("toUnsafeArrayWithoutLocal()", to_unsafe_array_without_local)
        .method("static ensureArrayObject($input)", ensure_array_object)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let mut input = args[0].clone();
    let flags = &args[1];
    let iterator_class = &args[2];
    if input.is_a("ArrayAccess")
        && loose(&Value::from(false), &Value::from(input.is_a("ArrayObject")))
    {
        this.set("input", input.clone())?;
        if loose(&Value::from(false), &Value::from(input.is_a("Traversable"))) {
            return Err(php::exception(
                r"Payum\Core\Exception\LogicException",
                &[&Value::from(
                    "Traversable interface must be implemented in case custom ArrayAccess instance \
                 given. It is because some php limitations.",
                )],
            )?);
        }
        input = php::iterator_to_array(&[&input])?;
    }
    this.call_of(
        "ArrayObject",
        "__construct",
        &[&input, flags, iterator_class],
    )?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    let default = &args[1];
    Ok(match this.item(key)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `getArray()`.
fn get_array(this: &Value, args: &[Value]) -> Outcome {
    let key = &args[0];
    let default = &args[1];
    this.call("ensureArrayObject", &[&this.call("get", &[key, default])?])
}

/// `replace()`.
fn replace(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    if loose(&Value::from(false), &php::is_iterable(&[input])?) {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&Value::from(
                r"Invalid input given. Should be an array or instance of \Traversable",
            )],
        )?);
    }
    for (index, value) in input.pairs()? {
        this.call("offsetSet", &[&index, &value])?;
    }
    Ok(Value::Null)
}

/// `defaults()`.
fn defaults(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    if loose(&Value::from(false), &php::is_iterable(&[input])?) {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&Value::from(
                r"Invalid input given. Should be an array or instance of \Traversable",
            )],
        )?);
    }
    for (index, value) in input.pairs()? {
        if this.item(&index)?.is_null() {
            this.call("offsetSet", &[&index, &value])?;
        }
    }
    Ok(Value::Null)
}

/// `validateNotEmpty()`.
fn validate_not_empty(this: &Value, args: &[Value]) -> Outcome {
    let mut required = args[0].clone();
    let throw_on_invalid = &args[1];
    required = if php::is_array(&[&required])?.is_truthy() {
        required.clone()
    } else {
        Value::from(php_array![required.clone()])
    };
    let mut empty = Value::from(PhpArray::new());
    for (_, r) in required.pairs()? {
        let value = this.item(&r)?;
        if !value.is_truthy() {
            php::assign(&mut empty, &[None], r.clone())?;
        }
    }
    if empty.is_truthy() && throw_on_invalid.is_truthy() {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("The %s fields are required."),
                &php::implode(&[&Value::from(", "), &empty])?,
            ])?],
        )?);
    }
    if empty.is_truthy() {
        return Ok(Value::from(false));
    }
    Ok(Value::from(true))
}

/// `validatedKeysSet()`.
fn validated_keys_set(this: &Value, args: &[Value]) -> Outcome {
    let mut required = args[0].clone();
    let throw_on_invalid = &args[1];
    required = if php::is_array(&[&required])?.is_truthy() {
        required.clone()
    } else {
        Value::from(php_array![required.clone()])
    };
    for (_, required) in required.pairs()? {
        if loose(
            &Value::from(false),
            &this.call("offsetExists", &[&required])?,
        ) {
            if throw_on_invalid.is_truthy() {
                return Err(php::exception(
                    r"Payum\Core\Exception\LogicException",
                    &[&php::sprintf(&[
                        &Value::from("The %s fields is not set."),
                        &required,
                    ])?],
                )?);
            }
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}

/// `offsetSet()`.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    let value = &args[1];
    if this.get("input")?.is_truthy() {
        this.assign_item("input", &[Some(index.clone())], value.clone())?;
    }
    this.call_of("ArrayObject", "offsetSet", &[index, value])
}

/// `offsetUnset()`.
fn offset_unset(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    if this.get("input")?.is_truthy() {
        this.unset_item("input", index)?;
    }
    this.call_of("ArrayObject", "offsetUnset", &[index])
}

/// `offsetGet()`.
fn offset_get(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    if this.call("offsetExists", &[index])?.is_truthy() {
        return this.call_of("ArrayObject", "offsetGet", &[index]);
    }
    Ok(Value::Null)
}

/// `toUnsafeArray()`.
fn to_unsafe_array(this: &Value, _: &[Value]) -> Outcome {
    let mut array = Value::from(PhpArray::new());
    for (name, value) in this.pairs()? {
        if value.is_a(r"Payum\Core\Security\SensitiveValue") {
            php::assign(&mut array, &[Some(name.clone())], value.call("get", &[])?)?;
            continue;
        }
        php::assign(&mut array, &[Some(name.clone())], value.clone())?;
    }
    Ok(array)
}

/// `toUnsafeArrayWithoutLocal()`.
fn to_unsafe_array_without_local(this: &Value, _: &[Value]) -> Outcome {
    let mut array = this.call("toUnsafeArray", &[])?;
    php::unset(&mut array, &Value::from("local"))?;
    Ok(array)
}

/// `ensureArrayObject()`.
fn ensure_array_object(_: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    Ok(if input.is_a(r"Payum\Core\Bridge\Spl\ArrayObject") {
        input.clone()
    } else {
        construct(CLASS, &[input])?
    })
}

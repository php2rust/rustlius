//! `Cursor`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Cursor/Cursor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Cursor\Cursor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly array $fields")
        .property("readonly ?Direction $direction")
        .method(
            "__construct(array $fields, ?Direction $direction = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("fields", args[0].clone())?;
    let direction = if args[1].is_null() {
        enum_case(r"Pagerfanta\Cursor\Direction", "Next")?
    } else {
        args[1].clone()
    };
    this.set("direction", direction)?;
    let fields = &args[0];
    if same(&Value::from(PhpArray::new()), fields) {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&Value::from("A cursor must have at least one field.")],
        )?);
    }
    for (key, value) in fields.pairs()? {
        if !php::is_string(&[&key])?.is_truthy() {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from(
                        "The fields of a cursor must be keyed by their sort key, \"%s\" given as a \
                 key.",
                    ),
                    &php::get_debug_type(&[&key])?,
                ])?],
            )?);
        }
        if !value.is_null() && !php::is_scalar(&[&value])?.is_truthy() {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from(
                        "The value of the \"%s\" cursor field must be a scalar or null, \"%s\" given.",
                    ),
                    &key,
                    &php::get_debug_type(&[&value])?,
                ])?],
            )?);
        }
    }
    Ok(Value::Null)
}

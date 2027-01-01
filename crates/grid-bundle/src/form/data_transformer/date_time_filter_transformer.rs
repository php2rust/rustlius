//! `DateTimeFilterTransformer`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Form/DataTransformer/DateTimeFilterTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Form\DataTransformer\DateTimeFilterTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .property("private readonly string $type")
        .method("__construct(string $type)", constructor)
        .method("transform(mixed $value): mixed", transform)
        .method("reverseTransform(mixed $value): mixed", reverse_transform)
        .register();
}

/// `$defaultTime`.
fn default_time() -> Value {
    Value::from(php_array![
        "from" => php_array!["hour" => "00", "minute" => "00"],
        "to" => php_array!["hour" => "23", "minute" => "59"],
    ])
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("type", args[0].clone())?;
    let type_ = &args[0];
    assert::one_of(&[type_, &php::array_keys(&[&default_time()])?])?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    Ok(value.clone())
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
    if !php::is_array(&[&value])?.is_truthy() {
        return Ok(value);
    }
    if !value.has_item(&Value::from("date"))?
        || !php::is_array(&[&value.item(&Value::from("date"))?])?.is_truthy()
        || !(match value
            .item(&Value::from("date"))?
            .item(&Value::from("year"))?
        {
            Value::Null => Value::from(false),
            value => value,
        })
        .is_truthy()
    {
        return Ok(value);
    }
    if !value.has_item(&Value::from("time"))?
        || !php::is_array(&[&value.item(&Value::from("time"))?])?.is_truthy()
    {
        return Ok(value);
    }
    for part in ["hour", "minute"] {
        let path = [Some("time".into()), Some(part.into())];
        let given = value.item(&"time".into())?.item(&part.into())?;
        let given = if same(&given, &"".into()) {
            default_time()
                .item(&this.get("type")?)?
                .item(&part.into())?
        } else {
            given
        };
        php::assign(&mut value, &path, given)?;
    }
    Ok(value)
}

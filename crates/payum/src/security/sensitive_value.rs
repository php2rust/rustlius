//! `SensitiveValue`.
//!
//! Upstream: payum/core/Payum/Core/Security/SensitiveValue.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\SensitiveValue";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["Serializable", "JsonSerializable", "Stringable"])
        .property("private $value")
        .setter("__construct($value)", "value")
        .getter("peek()", "value")
        .method("get()", get)
        .method("erase()", erase)
        .method("serialize()", serialize)
        .method("unserialize($serialized)", unserialize)
        .method("__serialize(): array", serialize_method)
        .method("__unserialize(array $data)", unserialize_method)
        .method("jsonSerialize()", json_serialize)
        .method("__toString()", to_string)
        .method("__clone()", clone)
        .method("__debugInfo()", debug_info)
        .method("static ensureSensitive($value)", ensure_sensitive)
        .register();
}

/// `get()`.
fn get(this: &Value, _: &[Value]) -> Outcome {
    let value = this.get("value")?;
    this.call("erase", &[])?;
    Ok(value)
}

/// `erase()`.
fn erase(this: &Value, _: &[Value]) -> Outcome {
    this.set("value", Value::Null)?;
    Ok(Value::Null)
}

/// `serialize()`.
fn serialize(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `unserialize()`.
fn unserialize(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `__serialize()`.
fn serialize_method(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(PhpArray::new()))
}

/// `__unserialize()`.
fn unserialize_method(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `jsonSerialize()`.
fn json_serialize(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(_: &Value, _: &[Value]) -> Outcome {
    Ok("".into())
}

/// `__clone()`.
fn clone(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"Payum\Core\Exception\LogicException",
        &[&Value::from("It is not permitted to close this object.")],
    )?)
}

/// `__debugInfo()`.
fn debug_info(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["value" => if php::is_scalar(&[&this.get("value")?])?.is_truthy() { call_static(r"Payum\Core\Security\Util\Mask", "mask", &[&this.get("value")?])? } else { "[FILTERED OUT]".into() }],
    ))
}

/// `ensureSensitive()`.
fn ensure_sensitive(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    Ok(if value.is_a(r"Payum\Core\Security\SensitiveValue") {
        value.clone()
    } else {
        construct(r"Payum\Core\Security\SensitiveValue", &[value])?
    })
}

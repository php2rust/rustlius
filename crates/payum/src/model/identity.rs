//! `Identity`.
//!
//! Upstream: payum/core/Payum/Core/Model/Identity.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\Identity";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Storage\IdentityInterface",
            "Stringable",
            "Serializable",
        ])
        .property("protected $class")
        .property("protected $id")
        .method("__construct($id, $class)", constructor)
        .getter("getClass()", "class")
        .getter("getId()", "id")
        .method("serialize()", serialize)
        .method("unserialize($serialized)", unserialize)
        .method("__serialize(): array", serialize_method)
        .method("__unserialize(array $data)", unserialize_method)
        .method("__toString()", to_string)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let class = &args[1];
    this.set("id", id.clone())?;
    this.set(
        "class",
        if php::is_object(&[class])?.is_truthy() {
            php::get_class(&[class])?
        } else {
            class.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `serialize()`.
fn serialize(this: &Value, _: &[Value]) -> Outcome {
    php::serialize(&[&Value::from(php_array![
        this.get("id")?,
        this.get("class")?
    ])])
}

/// `unserialize()`.
fn unserialize(this: &Value, args: &[Value]) -> Outcome {
    let serialized = &args[0];
    let list = php::unserialize(&[serialized])?;
    this.set("id", list.item(&Value::from(0))?)?;
    this.set("class", list.item(&Value::from(1))?)?;
    Ok(Value::Null)
}

/// `__serialize()`.
fn serialize_method(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![this.get("id")?, this.get("class")?]))
}

/// `__unserialize()`.
fn unserialize_method(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let list = data.clone();
    this.set("id", list.item(&Value::from(0))?)?;
    this.set("class", list.item(&Value::from(1))?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::concat(&[&this.get("class")?, &Value::from("#"), &this.get("id")?])
}

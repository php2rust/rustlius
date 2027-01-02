//! `Generic`.
//!
//! Upstream: payum/core/Payum/Core/Request/Generic.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\Generic";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Payum\Core\Model\ModelAwareInterface",
            r"Payum\Core\Model\ModelAggregateInterface",
            r"Payum\Core\Security\TokenAggregateInterface",
        ])
        .property("protected $model")
        .property("protected $firstModel")
        .property("protected $token")
        .method("__construct($model)", constructor)
        .getter("getModel()", "model")
        .method("setModel($model)", set_model)
        .getter("getToken()", "token")
        .getter("getFirstModel()", "firstModel")
        .method("protected setFirstModel($model)", set_first_model)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("setModel", &[model])?;
    if model.is_a(r"Payum\Core\Security\TokenInterface") {
        this.set("token", model.clone())?;
    }
    Ok(Value::Null)
}

/// `setModel()`.
fn set_model(this: &Value, args: &[Value]) -> Outcome {
    let mut model = args[0].clone();
    if php::is_array(&[&model])?.is_truthy() {
        model = construct("ArrayObject", &[&model])?;
    }
    this.set("model", model.clone())?;
    this.call("setFirstModel", &[&model])?;
    Ok(Value::Null)
}

/// `setFirstModel()`.
fn set_first_model(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    if this.get("firstModel")?.is_truthy() {
        return Ok(Value::Null);
    }
    if model.is_a(r"Payum\Core\Security\TokenInterface") {
        return Ok(Value::Null);
    }
    if model.is_a(r"Payum\Core\Storage\IdentityInterface") {
        return Ok(Value::Null);
    }
    this.set("firstModel", model.clone())?;
    Ok(Value::Null)
}

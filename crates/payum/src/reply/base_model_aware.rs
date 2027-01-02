//! `BaseModelAware`.
//!
//! Upstream: payum/core/Payum/Core/Reply/BaseModelAware.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Reply\BaseModelAware";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Payum\Core\Exception\LogicException")
        .implements(&[
            r"Payum\Core\Reply\ReplyInterface",
            r"Payum\Core\Model\ModelAwareInterface",
            r"Payum\Core\Model\ModelAggregateInterface",
        ])
        .property("protected $model")
        .method("__construct($model)", constructor)
        .getter("getModel()", "model")
        .method("setModel($model)", set_model)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("setModel", &[model])?;
    Ok(Value::Null)
}

/// `setModel()`.
fn set_model(this: &Value, args: &[Value]) -> Outcome {
    let mut model = args[0].clone();
    if php::is_array(&[&model])?.is_truthy() {
        model = construct("ArrayObject", &[&model])?;
    }
    this.set("model", model.clone())?;
    Ok(Value::Null)
}

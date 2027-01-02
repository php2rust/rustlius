//! `BaseGetStatus`.
//!
//! Upstream: payum/core/Payum/Core/Request/BaseGetStatus.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\BaseGetStatus";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Payum\Core\Request\Generic")
        .implements(&[r"Payum\Core\Request\GetStatusInterface"])
        .property("protected $status")
        .method("__construct($model)", constructor)
        .getter("getValue()", "status")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call_of(r"Payum\Core\Request\Generic", "__construct", &[model])?;
    this.call("markUnknown", &[])?;
    Ok(Value::Null)
}

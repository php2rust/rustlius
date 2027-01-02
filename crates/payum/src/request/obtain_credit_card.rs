//! `ObtainCreditCard`.
//!
//! Upstream: payum/core/Payum/Core/Request/ObtainCreditCard.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\ObtainCreditCard";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\Generic")
        .import(&[r"Payum\Core\Model\CreditCardInterface"])
        .property("protected $creditCard")
        .method(
            "__construct($firstModel = null, $currentModel = null)",
            constructor,
        )
        .setter("set(CreditCardInterface $creditCard)", "creditCard")
        .method("obtain()", obtain)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let first_model = &args[0];
    let current_model = &args[1];
    this.call_of(r"Payum\Core\Request\Generic", "__construct", &[first_model])?;
    this.call("setModel", &[current_model])?;
    Ok(Value::Null)
}

/// `obtain()`.
fn obtain(this: &Value, _: &[Value]) -> Outcome {
    if loose(&Value::from(false), &this.get("creditCard")?) {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&Value::from(
                "Credit card could not be obtained. It has to be set before obtain.",
            )],
        )?);
    }
    this.get("creditCard")
}

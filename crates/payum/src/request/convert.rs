//! `Convert`.
//!
//! Upstream: payum/core/Payum/Core/Request/Convert.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\Convert";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Payum\Core\Security\TokenInterface"])
        .property("protected $source")
        .property("protected $result")
        .property("protected $to")
        .property("private $token")
        .method(
            "__construct($source, $to, ?TokenInterface $token = null)",
            constructor,
        )
        .getter("getSource()", "source")
        .getter("getTo()", "to")
        .getter("getToken()", "token")
        .getter("getResult()", "result")
        .setter("setResult($result)", "result")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let source = &args[0];
    let to = &args[1];
    let token = &args[2];
    this.set("source", source.clone())?;
    this.set("to", to.clone())?;
    this.set("token", token.clone())?;
    Ok(Value::Null)
}

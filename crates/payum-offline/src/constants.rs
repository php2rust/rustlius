//! `Constants`.
//!
//! Upstream: payum/offline/Payum/Offline/Constants.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\Constants";

/// Registers the class.
pub fn declare() {
Class::new(CLASS).abstract_class()
.method("private __construct()", constructor)
.register();
}

/// `__construct()`.
fn constructor(_: &Value, _: &[Value]) -> Outcome {
Ok(Value::Null)
}

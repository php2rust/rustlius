//! `ResourceActions`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/ResourceActions.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\ResourceActions";

/// Registers the class.
pub fn declare() {
Class::new(CLASS)
.method("private __construct()", constructor)
.register();
}

/// `__construct()`.
fn constructor(_: &Value, _: &[Value]) -> Outcome {
Ok(Value::Null)
}

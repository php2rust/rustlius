//! `DefaultActionTrait`.
//!
//! Upstream: symfony/ux-live-component/src/DefaultActionTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn default_action(class: Class) -> Class {
    class.method("__invoke(): void", invoke)
}

/// `__invoke()`.
fn invoke(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

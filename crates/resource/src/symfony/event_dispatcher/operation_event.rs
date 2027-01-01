//! `OperationEvent`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/OperationEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\EventDispatcher\OperationEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent")
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .method("getOperation(): Operation", get_operation)
        .method("getContext(): Context", get_context)
        .register();
}

/// `getOperation()`.
fn get_operation(this: &Value, _: &[Value]) -> Outcome {
    let operation = this.call("getArgument", &[&Value::from("operation")])?;
    Ok(operation)
}

/// `getContext()`.
fn get_context(this: &Value, _: &[Value]) -> Outcome {
    let context = this.call("getArgument", &[&Value::from("context")])?;
    Ok(context)
}

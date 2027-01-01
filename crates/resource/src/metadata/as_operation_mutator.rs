//! `AsOperationMutator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/AsOperationMutator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\AsOperationMutator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $operationName")
        .method("__construct(string $operationName)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("operationName", args[0].clone())?;
    Ok(Value::Null)
}

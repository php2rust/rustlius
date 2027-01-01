//! `AsResourceMutator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/AsResourceMutator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\AsResourceMutator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $resourceClass")
        .method("__construct(string $resourceClass)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceClass", args[0].clone())?;
    Ok(Value::Null)
}

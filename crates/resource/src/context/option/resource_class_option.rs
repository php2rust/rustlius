//! `ResourceClassOption`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Context/Option/ResourceClassOption.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Context\Option\ResourceClassOption";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $resourceClass")
        .method("__construct(string $resourceClass)", constructor)
        .getter("resourceClass(): string", "resourceClass")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceClass", args[0].clone())?;
    Ok(Value::Null)
}

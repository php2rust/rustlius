//! `MetadataOption`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Context/Option/MetadataOption.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Context\Option\MetadataOption";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Resource\Metadata\MetadataInterface"])
        .property("private MetadataInterface $metadata")
        .method("__construct(MetadataInterface $metadata)", constructor)
        .getter("metadata(): MetadataInterface", "metadata")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("metadata", args[0].clone())?;
    Ok(Value::Null)
}

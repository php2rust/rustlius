//! `ResourceMetadataCollection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/ResourceMetadataCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("ArrayObject")
        .import(&[r"Sylius\Resource\Metadata\Operation"])
        .method(
            "getOperation(string $resourceAlias, string $name): Operation",
            get_operation,
        )
        .register();
}

/// `getOperation()`.
fn get_operation(this: &Value, args: &[Value]) -> Outcome {
    let resource_alias = &args[0];
    let name = &args[1];
    for (_, current) in this.call("getIterator", &[])?.pairs()? {
        if same(&current.call("getAlias", &[])?, resource_alias)
            && current.call("hasOperation", &[name])?.is_truthy()
        {
            return current.call("getOperation", &[name]);
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from("Operation \"%s\" for \"%s\" resource was not found."),
            name,
            resource_alias,
        ])?],
    )?)
}

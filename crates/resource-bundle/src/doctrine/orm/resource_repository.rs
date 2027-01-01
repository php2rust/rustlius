//! `ResourceRepositoryTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Doctrine/ORM/ResourceRepositoryTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn resource_repository(class: Class) -> Class {
    class
        .uses(crate::doctrine::orm::create_paginator::create_paginator)
        .method(
            r"add(\Sylius\Resource\Model\ResourceInterface $resource): void",
            add,
        )
        .method(
            r"remove(\Sylius\Resource\Model\ResourceInterface $resource): void",
            remove,
        )
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    this.call("getEntityManager", &[])?
        .call("persist", &[resource])?;
    this.call("getEntityManager", &[])?.call("flush", &[])?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    if !this
        .call("find", &[&resource.call("getId", &[])?])?
        .is_null()
    {
        this.call("getEntityManager", &[])?
            .call("remove", &[resource])?;
        this.call("getEntityManager", &[])?.call("flush", &[])?;
    }
    Ok(Value::Null)
}

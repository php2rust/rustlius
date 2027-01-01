//! `ResourceLivePropTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component/ResourceLivePropTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn resource_live_prop(class: Class) -> Class {
    class
        .property(
            r"protected \Sylius\Resource\Doctrine\Persistence\RepositoryInterface $repository",
        )
        .method(
            r"hydrateResource(mixed $value): ?\Sylius\Resource\Model\ResourceInterface",
            hydrate_resource,
        )
        .method(
            r"dehydrateResource(\Sylius\Resource\Model\ResourceInterface|null $resource): mixed",
            dehydrate_resource,
        )
        .setter(
            "protected initialize(\
                 \\Sylius\\Resource\\Doctrine\\Persistence\\RepositoryInterface $repository): \
                 void",
            "repository",
        )
}

/// `hydrateResource()`.
fn hydrate_resource(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_null() {
        return this.get("repository")?.call("find", &[value]);
    }
    Ok(Value::Null)
}

/// `dehydrateResource()`.
fn dehydrate_resource(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    Ok(match resource.clone() {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
}

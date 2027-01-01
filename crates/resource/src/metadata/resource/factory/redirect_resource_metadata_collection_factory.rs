//! `RedirectResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/RedirectResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\RedirectResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
            r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactory",
        ])
        .property("private OperationRouteNameFactory $operationRouteNameFactory")
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .method(
            "__construct(\
                 OperationRouteNameFactory $operationRouteNameFactory, \
                 ResourceMetadataCollectionFactoryInterface $decorated)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private addDefaults(ResourceMetadata $resource, HttpOperation $operation): Operation",
            add_defaults,
        )
        .method(
            "private setRedirectIfRouteExists(\
                 ResourceMetadata $resource, HttpOperation $operation, string $shortName): \
                 ?Operation",
            set_redirect_if_route_exists,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("operationRouteNameFactory", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_collection_metadata =
        this.get("decorated")?.call("create", &[resource_class])?;
    for (i, mut resource) in resource_collection_metadata
        .call("getIterator", &[])?
        .pairs()?
    {
        let operations = match resource.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        };
        for (_, operation) in operations.pairs()? {
            if !operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") {
                continue;
            }
            let key = operation.call("getName", &[])?;
            operations.call(
                "add",
                &[&key, &this.call("addDefaults", &[&resource, &operation])?],
            )?;
        }
        resource = resource.call("withOperations", &[&operations])?;
        php::assign(
            &mut resource_collection_metadata,
            &[Some(i.clone())],
            resource.clone(),
        )?;
    }
    Ok(resource_collection_metadata)
}

/// `addDefaults()`.
fn add_defaults(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let operation = &args[1];
    let mut new_operation;
    if !operation.call("getRedirectToRoute", &[])?.is_null() {
        return Ok(operation.clone());
    }
    if operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface") {
        new_operation = this.call(
            "setRedirectIfRouteExists",
            &[resource, operation, &Value::from("index")],
        )?;
        if !new_operation.is_null() {
            return Ok(new_operation);
        }
    }
    if operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface")
        || operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface")
    {
        new_operation = this.call(
            "setRedirectIfRouteExists",
            &[resource, operation, &Value::from("show")],
        )?;
        if !new_operation.is_null() {
            return Ok(new_operation);
        }
        new_operation = this.call(
            "setRedirectIfRouteExists",
            &[resource, operation, &Value::from("index")],
        )?;
        if !new_operation.is_null() {
            return Ok(new_operation);
        }
    }
    if operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface") {
        new_operation = this.call(
            "setRedirectIfRouteExists",
            &[resource, operation, &Value::from("index")],
        )?;
        if !new_operation.is_null() {
            return Ok(new_operation);
        }
    }
    Ok(operation.clone())
}

/// `setRedirectIfRouteExists()`.
fn set_redirect_if_route_exists(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let operation = &args[1];
    let short_name = &args[2];
    let route_name = this
        .get("operationRouteNameFactory")?
        .call("createRouteName", &[operation, short_name])?;
    if resource.call("hasOperation", &[&route_name])?.is_truthy() {
        return operation.call("withRedirectToRoute", &[&route_name]);
    }
    Ok(Value::Null)
}

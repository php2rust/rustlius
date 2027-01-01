//! `AttributesOperationRouteFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/AttributesOperationRouteFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Routing\Factory\AttributesOperationRouteFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Symfony\Routing\Factory\AttributesOperationRouteFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
            r"Symfony\Component\Routing\Route",
            r"Symfony\Component\Routing\RouteCollection",
        ])
        .property("private RegistryInterface $resourceRegistry")
        .property("private OperationRouteFactoryInterface $operationRouteFactory")
        .property("private ResourceMetadataCollectionFactoryInterface $resourceMetadataFactory")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, OperationRouteFactoryInterface \
                 $operationRouteFactory, ResourceMetadataCollectionFactoryInterface \
                 $resourceMetadataFactory)",
            constructor,
        )
        .method(
            "createRouteForClass(RouteCollection $routeCollection, string $className): void",
            create_route_for_class,
        )
        .method(
            "private createRoutesForResource(\
                 RouteCollection $routeCollection, ResourceMetadata $resource): void",
            create_routes_for_resource,
        )
        .method(
            "private addRouteForOperation(\
                 RouteCollection $routeCollection, ResourceMetadata $resource, HttpOperation \
                 $operation): void",
            add_route_for_operation,
        )
        .method(
            "private createRoute(\
                 MetadataInterface $metadata, ResourceMetadata $resource, HttpOperation \
                 $operation): Route",
            create_route,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("operationRouteFactory", args[1].clone())?;
    this.set("resourceMetadataFactory", args[2].clone())?;
    Ok(Value::Null)
}

/// `createRouteForClass()`.
fn create_route_for_class(this: &Value, args: &[Value]) -> Outcome {
    let route_collection = &args[0];
    let class_name = &args[1];
    let resource_metadata = this
        .get("resourceMetadataFactory")?
        .call("create", &[class_name])?;
    for (_, resource) in resource_metadata.call("getIterator", &[])?.pairs()? {
        this.call("createRoutesForResource", &[route_collection, &resource])?;
    }
    Ok(Value::Null)
}

/// `createRoutesForResource()`.
fn create_routes_for_resource(this: &Value, args: &[Value]) -> Outcome {
    let route_collection = &args[0];
    let resource = &args[1];
    for (_, operation) in (match resource.call("getOperations", &[])? {
        Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
        value => value,
    })
    .pairs()?
    {
        if !operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") {
            continue;
        }
        this.call(
            "addRouteForOperation",
            &[route_collection, resource, &operation],
        )?;
    }
    Ok(Value::Null)
}

/// `addRouteForOperation()`.
fn add_route_for_operation(this: &Value, args: &[Value]) -> Outcome {
    let route_collection = &args[0];
    let resource = &args[1];
    let operation = &args[2];
    let metadata = this.get("resourceRegistry")?.call(
        "get",
        &[&match resource.call("getAlias", &[])? {
            Value::Null => "".into(),
            value => value,
        }],
    )?;
    let route_name = operation.call("getRouteName", &[])?;
    assert::not_null(&[
        &route_name,
        &php::sprintf(&[
            &Value::from("Operation %s has no route name. Please define one."),
            &php::class_of(operation),
        ])?,
    ])?;
    let route = this.call("createRoute", &[&metadata, resource, operation])?;
    route_collection.call("add", &[&route_name, &route])?;
    Ok(Value::Null)
}

/// `createRoute()`.
fn create_route(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let resource = &args[1];
    let operation = &args[2];
    this.get("operationRouteFactory")?
        .call("create", &[metadata, resource, operation])
}

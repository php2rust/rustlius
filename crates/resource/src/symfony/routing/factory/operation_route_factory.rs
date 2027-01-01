//! `OperationRouteFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/OperationRouteFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Routing\Factory\OperationRouteFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\Routing\Factory\OperationRouteFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Metadata\Operation\PathSegmentNameGeneratorInterface",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\OperationRoutePathFactoryInterface",
            r"Symfony\Component\Routing\Route",
        ])
        .property("private OperationRoutePathFactoryInterface $routePathFactory")
        .property("private PathSegmentNameGeneratorInterface $pathSegmentNameGenerator")
        .property("private bool $routingPathBcLayer")
        .method(
            "__construct(\
                 OperationRoutePathFactoryInterface $routePathFactory, \
                 PathSegmentNameGeneratorInterface $pathSegmentNameGenerator, bool \
                 $routingPathBcLayer = true)",
            constructor,
        )
        .method(
            "create(\
                 MetadataInterface $metadata, ResourceMetadata $resource, HttpOperation \
                 $operation): Route",
            create,
        )
        .method(
            "private getDefaultRoutePath(\
                 MetadataInterface $legacyMetadata, ResourceMetadata $resource, HttpOperation \
                 $operation): string",
            get_default_route_path,
        )
        .method(
            "private getDefaultRoutePathForOperation(\
                 MetadataInterface $legacyMetadata, ResourceMetadata $resource, HttpOperation \
                 $operation): string",
            get_default_route_path_for_operation,
        )
        .method(
            "private getRootPath(\
                 MetadataInterface $legacyMetadata, ResourceMetadata $resource): string",
            get_root_path,
        )
        .method(
            "private getSyliusOptions(\
                 ResourceMetadata $resource, HttpOperation $operation): array",
            get_sylius_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("routePathFactory", args[0].clone())?;
    this.set("pathSegmentNameGenerator", args[1].clone())?;
    this.set("routingPathBcLayer", args[2].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let resource = &args[1];
    let operation = &args[2];
    let mut route_path = match operation.call("getPath", &[])? {
        Value::Null => this.call("getDefaultRoutePath", &[metadata, resource, operation])?,
        value => value,
    };
    let route_prefix = operation.call("getRoutePrefix", &[])?;
    if !route_prefix.is_null() {
        route_path = php::sprintf(&[
            &Value::from("%s/%s"),
            &php::rtrim(&[&route_prefix, &Value::from("/")])?,
            &php::ltrim(&[&route_path, &Value::from("/")])?,
        ])?;
    }
    construct(
        r"Symfony\Component\Routing\Route",
        &[
            &route_path,
            &Value::from(
                php_array!["_controller" => "sylius.main_controller", "_sylius" => this.call("getSyliusOptions", &[resource, operation])?],
            ),
            &match operation.call("getRouteRequirements", &[])? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
            &Value::from(PhpArray::new()),
            &Value::from(""),
            &Value::from(PhpArray::new()),
            &match operation.call("getMethods", &[])? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
            &operation.call("getRouteCondition", &[])?,
        ],
    )
}

/// `getDefaultRoutePath()`.
fn get_default_route_path(this: &Value, args: &[Value]) -> Outcome {
    let legacy_metadata = &args[0];
    let resource = &args[1];
    let operation = &args[2];
    this.call(
        "getDefaultRoutePathForOperation",
        &[legacy_metadata, resource, operation],
    )
}

/// `getDefaultRoutePathForOperation()`.
fn get_default_route_path_for_operation(this: &Value, args: &[Value]) -> Outcome {
    let legacy_metadata = &args[0];
    let resource = &args[1];
    let operation = &args[2];
    let path = operation.call("getPath", &[])?;
    if !path.is_null() {
        return Ok(path);
    }
    this.get("routePathFactory")?.call(
        "createRoutePath",
        &[
            operation,
            &this.call("getRootPath", &[legacy_metadata, resource])?,
        ],
    )
}

/// `getRootPath()`.
fn get_root_path(this: &Value, args: &[Value]) -> Outcome {
    let legacy_metadata = &args[0];
    let resource = &args[1];
    if this.get("routingPathBcLayer")?.is_truthy() {
        if !php::class_exists(&[&Value::from(r"Gedmo\Sluggable\Util\Urlizer")])?.is_truthy()
            || !php::class_exists(&[&Value::from(r"Behat\Transliterator\Transliterator")])?
                .is_truthy()
        {
            return Err(php::exception(
                r"Sylius\Resource\Exception\RuntimeException",
                &[&Value::from(
                    "Cannot use the routing bc-layer when the \"behat/transliterator\" package is \
                 not installed. Try to disable the routing path bc-layer in the Sylius Resource \
                 Bundle configuration using \"sylius_resource.routing_path_bc_layer: false\"",
                )],
            )?);
        }
        return call_static(
            r"Gedmo\Sluggable\Util\Urlizer",
            "urlize",
            &[&legacy_metadata.call("getPluralName", &[])?],
        );
    }
    this.get("pathSegmentNameGenerator")?.call(
        "getSegmentName",
        &[
            &match resource.call("getPluralName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
            &Value::from(false),
        ],
    )
}

/// `getSyliusOptions()`.
fn get_sylius_options(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let operation = &args[1];
    let mut options = Value::from(php_array!["resource" => resource.call("getAlias", &[])?]);
    let section = resource.call("getSection", &[])?;
    if !section.is_null() {
        php::assign(&mut options, &[Some("section".into())], section.clone())?;
    }
    let vars = operation.call("getVars", &[])?;
    if !vars.is_null() {
        php::assign(&mut options, &[Some("vars".into())], vars.clone())?;
    }
    Ok(options)
}

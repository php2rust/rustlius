//! `HttpOperationInitiator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Operation/HttpOperationInitiator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Operation\HttpOperationInitiator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Metadata\Operation\HttpOperationInitiatorInterface"])
        .import(&[
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
            r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolverInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private RegistryInterface $resourceRegistry")
        .property(
            "private ResourceMetadataCollectionFactoryInterface $resourceMetadataCollectionFactory",
        )
        .property("private ?VarsResolverInterface $varsResolver")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, \
                 ResourceMetadataCollectionFactoryInterface $resourceMetadataCollectionFactory, \
                 ?VarsResolverInterface $varsResolver = null)",
            constructor,
        )
        .method(
            "initializeOperation(Request $request): ?HttpOperation",
            initialize_operation,
        )
        .method(
            "private getOperationWithVars(HttpOperation $operation): HttpOperation",
            get_operation_with_vars,
        )
        .method("private resolveVars(array $vars): array", resolve_vars)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("resourceMetadataCollectionFactory", args[1].clone())?;
    this.set("varsResolver", args[2].clone())?;
    let vars_resolver = &args[2];
    if vars_resolver.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.14"),
            &Value::from(
                "Not passing an instance of \"%s\" as the third constructor argument for \
                 \"%s\" is deprecated and will not be supported in 2.0.",
            ),
            &Value::from(r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolverInterface"),
            &Value::from(r"Sylius\Resource\Metadata\Operation\HttpOperationInitiator"),
        ])?;
    }
    Ok(Value::Null)
}

/// `initializeOperation()`.
fn initialize_operation(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let attributes;
    let metadata;
    let operation_name = request
        .get("attributes")?
        .call("get", &[&Value::from("_route")])?;
    attributes = request
        .get("attributes")?
        .call("all", &[&Value::from("_sylius")])?;
    let mut sylius_options = attributes.clone();
    let resource = attributes.item(&Value::from("resource"))?;
    if same(&Value::from(PhpArray::new()), &sylius_options)
        || resource.is_null()
        || operation_name.is_null()
    {
        return Ok(Value::Null);
    }
    if php::str_contains(&[&resource, &Value::from(".")])?.is_truthy() {
        metadata = this.get("resourceRegistry")?.call("get", &[&resource])?;
    } else {
        metadata = this
            .get("resourceRegistry")?
            .call("getByClass", &[&resource])?;
    }
    php::assign(
        &mut sylius_options,
        &[Some("resource_class".into())],
        metadata.call("getClass", &[&Value::from("model")])?,
    )?;
    request
        .get("attributes")?
        .call("set", &[&Value::from("_sylius"), &sylius_options])?;
    let operation = this
        .get("resourceMetadataCollectionFactory")?
        .call(
            "create",
            &[&metadata.call("getClass", &[&Value::from("model")])?],
        )?
        .call(
            "getOperation",
            &[&metadata.call("getAlias", &[])?, &operation_name],
        )?;
    this.call("getOperationWithVars", &[&operation])
}

/// `getOperationWithVars()`.
fn get_operation_with_vars(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let operation_vars = operation.call("getVars", &[])?;
    let resolved_operation_vars = if operation_vars.is_null() {
        Value::Null
    } else {
        this.call("resolveVars", &[&operation_vars])?
    };
    let resource_vars = match operation.call("getResource", &[])? {
        Value::Null => Value::Null,
        object => object.call("getVars", &[])?,
    };
    let resolved_resource_vars = if resource_vars.is_null() {
        Value::Null
    } else {
        this.call("resolveVars", &[&resource_vars])?
    };
    if resolved_operation_vars.is_null() && resolved_resource_vars.is_null() {
        return Ok(operation.clone());
    }
    let merged_vars = php::array_merge(&[
        &match resolved_resource_vars.clone() {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
        &match resolved_operation_vars.clone() {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    ])?;
    operation.call("withVars", &[&merged_vars])
}

/// `resolveVars()`.
fn resolve_vars(this: &Value, args: &[Value]) -> Outcome {
    let vars = &args[0];
    if this.get("varsResolver")?.is_null() {
        return Ok(vars.clone());
    }
    this.get("varsResolver")?.call("resolve", &[vars])
}

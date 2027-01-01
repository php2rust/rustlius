//! `OperationDefaultsTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/OperationDefaultsTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn operation_defaults(class: Class) -> Class {
    class
.method("private getResourceWithDefaults(\
                 string $resourceClass, \\Sylius\\Resource\\Metadata\\ResourceMetadata \
                 $resource, \\Sylius\\Resource\\Metadata\\MetadataInterface \
                 $resourceConfiguration): \\Sylius\\Resource\\Metadata\\ResourceMetadata", get_resource_with_defaults)
.method("private getOperationWithDefaults(\
                 \\Sylius\\Resource\\Metadata\\Operation $operation, \
                 \\Sylius\\Resource\\Metadata\\ResourceMetadata $resource, \
                 \\Sylius\\Resource\\Symfony\\Routing\\Factory\\RouteName\\OperationRouteNameFactoryInterface \
                 $operationRouteNameFactory, \\Sylius\\Resource\\Metadata\\RegistryInterface \
                 $resourceRegistry): array", get_operation_with_defaults)
.method("private buildFormOptions(\
                 \\Sylius\\Resource\\Metadata\\Operation $operation, \
                 \\Sylius\\Resource\\Metadata\\MetadataInterface $resourceConfiguration): \
                 array", build_form_options)
}

/// `getResourceWithDefaults()`.
fn get_resource_with_defaults(_: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource = args[1].clone();
    let resource_configuration = &args[2];
    resource = resource.call("withClass", &[resource_class])?;
    if resource.call("getAlias", &[])?.is_null() {
        resource = resource.call(
            "withAlias",
            &[&resource_configuration.call("getAlias", &[])?],
        )?;
    }
    if resource.call("getApplicationName", &[])?.is_null() {
        resource = resource.call(
            "withApplicationName",
            &[&resource_configuration.call("getApplicationName", &[])?],
        )?;
    }
    if resource.call("getName", &[])?.is_null() {
        resource = resource.call("withName", &[&resource_configuration.call("getName", &[])?])?;
    }
    Ok(resource)
}

/// `getOperationWithDefaults()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn get_operation_with_defaults(this: &Value, args: &[Value]) -> Outcome {
    let mut operation = args[0].clone();
    let mut resource = args[1].clone();
    let operation_route_name_factory = &args[2];
    let resource_registry = &args[3];
    let resource_configuration = resource_registry.call(
        "get",
        &[&match resource.call("getAlias", &[])? {
            Value::Null => "".into(),
            value => value,
        }],
    )?;
    operation = operation.call("withResource", &[&resource])?;
    if resource.call("getName", &[])?.is_null() {
        let resource_name = resource_configuration.call("getName", &[])?;
        resource = resource.call("withName", &[&resource_name])?;
        operation = operation.call("withResource", &[&resource])?;
    }
    if resource.call("getPluralName", &[])?.is_null() {
        let resource_plural_name = resource_configuration.call("getPluralName", &[])?;
        resource = resource.call("withPluralName", &[&resource_plural_name])?;
        operation = operation.call("withResource", &[&resource])?;
    }
    if operation.call("getNormalizationContext", &[])?.is_null() {
        operation = operation.call(
            "withNormalizationContext",
            &[&resource.call("getNormalizationContext", &[])?],
        )?;
    }
    if operation.call("getDenormalizationContext", &[])?.is_null() {
        operation = operation.call(
            "withDenormalizationContext",
            &[&resource.call("getDenormalizationContext", &[])?],
        )?;
    }
    if operation.call("getValidationContext", &[])?.is_null() {
        operation = operation.call(
            "withValidationContext",
            &[&resource.call("getValidationContext", &[])?],
        )?;
    }
    operation = operation.call("withResource", &[&resource])?;
    if operation.call("getRepository", &[])?.is_null() {
        operation = operation.call(
            "withRepository",
            &[&resource_configuration.call("getServiceId", &[&Value::from("repository")])?],
        )?;
    }
    if operation.call("getFormType", &[])?.is_null() {
        let mut form_type = resource.call("getFormType", &[])?;
        if form_type.is_null() {
            form_type = if resource_configuration
                .call("hasClass", &[&Value::from("form")])?
                .is_truthy()
            {
                resource_configuration.call("getClass", &[&Value::from("form")])?
            } else {
                Value::Null
            };
        }
        if !form_type.is_null() {
            operation = operation.call("withFormType", &[&form_type])?;
        }
    }
    if !operation.call("getFormType", &[])?.is_null() {
        let form_options = this.call("buildFormOptions", &[&operation, &resource_configuration])?;
        operation = operation.call("withFormOptions", &[&form_options])?;
    }
    if operation.is_a(r"Sylius\Resource\Metadata\HttpOperation") {
        if operation.call("getRoutePrefix", &[])?.is_null() {
            operation =
                operation.call("withRoutePrefix", &[&resource.call("getRoutePrefix", &[])?])?;
        }
        if operation.call("getRouteCondition", &[])?.is_null() {
            operation = operation.call(
                "withRouteCondition",
                &[&resource.call("getRouteCondition", &[])?],
            )?;
        }
        if operation.call("getTwigContextFactory", &[])?.is_null() {
            operation = operation.call(
                "withTwigContextFactory",
                &[&Value::from("sylius.twig.context.factory.default")],
            )?;
        }
        let mut route_name = operation.call("getRouteName", &[])?;
        if route_name.is_null() {
            route_name = operation_route_name_factory.call("createRouteName", &[&operation])?;
            operation = operation.call("withRouteName", &[&route_name])?;
        }
        if operation.call("getResponder", &[])?.is_null() {
            operation = operation.call(
                "withResponder",
                &[&Value::from(
                    r"Sylius\Resource\Symfony\Request\State\Responder",
                )],
            )?;
        }
        operation = operation.call("withName", &[&route_name])?;
    }
    let operation_name = operation.call("getName", &[])?;
    Ok(Value::from(php_array![
        operation_name.clone(),
        operation.clone()
    ]))
}

/// `buildFormOptions()`.
fn build_form_options(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let resource_configuration = &args[1];
    let mut form_options = php::array_merge(&[
        &Value::from(
            php_array!["data_class" => resource_configuration.call("getClass", &[&Value::from("model")])?],
        ),
        &match operation.call("getFormOptions", &[])? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    ])?;
    let validation_groups = operation
        .call("getValidationContext", &[])?
        .item(&Value::from("groups"))?;
    if !validation_groups.is_null() {
        form_options = php::array_merge(&[
            &Value::from(php_array!["validation_groups" => validation_groups.clone()]),
            &form_options,
        ])?;
    }
    Ok(form_options)
}

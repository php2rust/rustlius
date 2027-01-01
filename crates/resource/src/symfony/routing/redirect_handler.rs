//! `RedirectHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/RedirectHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Routing\RedirectHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\Routing\RedirectHandlerInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Storage\FilterStorageInterface",
            r"Sylius\Resource\Metadata\HttpOperation",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Symfony\ExpressionLanguage\ArgumentParserInterface",
            r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactoryInterface",
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private RouterInterface $router")
        .property("private ArgumentParserInterface $argumentParser")
        .property("private OperationRouteNameFactoryInterface $operationRouteNameFactory")
        .property("private ?FilterStorageInterface $filterStorage")
        .method(
            "__construct(\
                 RouterInterface $router, ArgumentParserInterface $argumentParser, \
                 OperationRouteNameFactoryInterface $operationRouteNameFactory, \
                 ?FilterStorageInterface $filterStorage = null)",
            constructor,
        )
        .method(
            "redirectToResource(\
                 mixed $data, HttpOperation $operation, Request $request): RedirectResponse",
            redirect_to_resource,
        )
        .method(
            "redirectToOperation(\
                 mixed $data, HttpOperation $operation, Request $request, string \
                 $newOperation): RedirectResponse",
            redirect_to_operation,
        )
        .method(
            "redirectToRoute(\
                 mixed $data, string $route, array $parameters = []): RedirectResponse",
            redirect_to_route,
        )
        .method(
            "private getRouteArguments(mixed $data, HttpOperation $operation): array",
            get_route_arguments,
        )
        .method(
            "private parseResourceValues(\
                 ResourceMetadata $resource, array $parameters, mixed $data): array",
            parse_resource_values,
        )
        .method(
            "private parseStringValue(string $value, array $variables): mixed",
            parse_string_value,
        )
        .method(
            "private isValidReferer(string $referer, Request $request): bool",
            is_valid_referer,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("argumentParser", args[1].clone())?;
    this.set("operationRouteNameFactory", args[2].clone())?;
    this.set("filterStorage", args[3].clone())?;
    Ok(Value::Null)
}

/// `redirectToResource()`.
fn redirect_to_resource(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let request = &args[2];
    if same(
        &Value::from("referer"),
        &operation.call("getRedirectTo", &[])?,
    ) {
        let referer = request
            .get("headers")?
            .call("get", &[&Value::from("referer")])?;
        if !referer.is_null()
            && this
                .call("isValidReferer", &[&referer, request])?
                .is_truthy()
        {
            return construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&referer],
            );
        }
    }
    let route = operation.call("getRedirectToRoute", &[])?;
    if route.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Operation \"%s\" has no redirection route, but it should."),
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let parameters = this.call("getRouteArguments", &[data, operation])?;
    this.call("redirectToRoute", &[data, &route, &parameters])
}

/// `redirectToOperation()`.
fn redirect_to_operation(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let new_operation = &args[3];
    let route = this
        .get("operationRouteNameFactory")?
        .call("createRouteName", &[operation, new_operation])?;
    let parameters = this.call("getRouteArguments", &[data, operation])?;
    this.call("redirectToRoute", &[data, &route, &parameters])
}

/// `redirectToRoute()`.
fn redirect_to_route(this: &Value, args: &[Value]) -> Outcome {
    let route = &args[1];
    let mut parameters = args[2].clone();
    if php::str_ends_with(&[route, &Value::from("_index")])?.is_truthy()
        && same(&Value::from(PhpArray::new()), &parameters)
    {
        parameters = match match this.get("filterStorage")? {
            Value::Null => Value::Null,
            object => object.call("all", &[])?,
        } {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("router")?
            .call("generate", &[route, &parameters])?],
    )
}

/// `getRouteArguments()`.
fn get_route_arguments(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let resource = operation.call("getResource", &[])?;
    if resource.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Operation \"%s\" has no resource, but it should."),
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let mut redirect_arguments = match operation.call("getRedirectArguments", &[])? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if same(&Value::from(PhpArray::new()), &redirect_arguments)
        && !operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface")
        && !operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface")
    {
        let identifier = match resource.call("getIdentifier", &[])? {
            Value::Null => "id".into(),
            value => value,
        };
        php::assign(
            &mut redirect_arguments,
            &[Some(identifier.clone())],
            php::concat(&[&Value::from("resource."), &identifier])?,
        )?;
    }
    this.call(
        "parseResourceValues",
        &[&resource, &redirect_arguments, data],
    )
}

/// `parseResourceValues()`.
fn parse_resource_values(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let mut parameters = args[1].clone();
    let data = &args[2];
    let accessor = call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?;
    for (key, value) in parameters.pairs()? {
        if php::is_array(&[&value])?.is_truthy() {
            php::assign(
                &mut parameters,
                &[Some(key.clone())],
                this.call("parseResourceValues", &[resource, &value, data])?,
            )?;
            continue;
        }
        if !php::is_scalar(&[&value])?.is_truthy() {
            return Err(php::exception(
                r"Sylius\Resource\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Parameter \"%s\" should be a scalar or an array."),
                    &key,
                ])?],
            )?);
        }
        if php::is_string(&[&value])?.is_truthy()
            && php::str_starts_with(&[&value, &Value::from("resource.")])?.is_truthy()
        {
            let property_path = php::substr(&[&value, &Value::from(9)])?;
            if php::is_object(&[data])?.is_truthy()
                && accessor
                    .call("isReadable", &[data, &property_path])?
                    .is_truthy()
            {
                php::assign(
                    &mut parameters,
                    &[Some(key.clone())],
                    accessor.call("getValue", &[data, &property_path])?,
                )?;
                continue;
            }
        }
        let mut variables = Value::from(php_array!["resource" => data.clone()]);
        let resource_name = resource.call("getName", &[])?;
        if !resource_name.is_null() {
            php::assign(&mut variables, &[Some(resource_name.clone())], data.clone())?;
        }
        php::assign(
            &mut parameters,
            &[Some(key.clone())],
            if php::is_string(&[&value])?.is_truthy() {
                this.call("parseStringValue", &[&value, &variables])?
            } else {
                value.clone()
            },
        )?;
    }
    Ok(parameters)
}

/// `parseStringValue()`.
fn parse_string_value(this: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
    let variables = &args[1];
    if !php::str_starts_with(&[&value, &Value::from("@=")])?.is_truthy() {
        value = php::concat(&[&Value::from("@="), &value])?;
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.14"),
            &Value::from(
                "You passed \"%s\" as a string value in your redirect arguments. If this is a \
                 value that needs to be parsed using the expression language, please prefix \
                 your string with \"@=\". In your case, use \"@=%s\".\"",
            ),
            &value,
            &value,
        ])?;
    }
    if !php::str_starts_with(&[&value, &Value::from("@=")])?.is_truthy() {
        return Ok(value);
    }
    value = php::substr(&[&value, &Value::from(2)])?;
    this.get("argumentParser")?
        .call("parseExpression", &[&value, variables])
}

/// `isValidReferer()`.
fn is_valid_referer(_: &Value, args: &[Value]) -> Outcome {
    let referer = &args[0];
    let request = &args[1];
    let parsed = php::parse_url(&[referer])?;
    if same(&parsed, &Value::from(false)) {
        return Ok(Value::from(false));
    }
    if !parsed.has_item(&Value::from("host"))? {
        return Ok(Value::from(true));
    }
    Ok(Value::from(same(
        &parsed.item(&Value::from("host"))?,
        &request.call("getHost", &[])?,
    )))
}

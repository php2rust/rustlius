//! `RepositoryArgumentResolver`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Request/RepositoryArgumentResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Request\RepositoryArgumentResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            "ReflectionFunctionAbstract",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .method(
            "getArguments(Request $request, ReflectionFunctionAbstract $reflector): array",
            get_arguments,
        )
        .method(
            "private filterPrivateArguments(array $arguments): array",
            filter_private_arguments,
        )
        .method(
            "private hasOnlyOneRequiredArrayParameter(\
                 ReflectionFunctionAbstract $reflector): bool",
            has_only_one_required_array_parameter,
        )
        .register();
}

/// `getArguments()`.
fn get_arguments(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let reflector = &args[1];
    let all_arguments = Value::from(php_array![
        request
            .get("attributes")?
            .call("all", &[&Value::from("_route_params")])?,
        request.get("query")?.call("all", &[])?,
        request.get("request")?.call("all", &[])?
    ]);
    for (_, mut arguments) in all_arguments.pairs()? {
        let matched_arguments = call_static(
            r"Sylius\Resource\Reflection\Filter\FunctionArgumentsFilter",
            "filter",
            &[reflector, &arguments],
        )?;
        if same(&Value::from(0), &php::count(&[&matched_arguments])?)
            && this
                .call("hasOnlyOneRequiredArrayParameter", &[reflector])?
                .is_truthy()
        {
            arguments = this.call("filterPrivateArguments", &[&arguments])?;
            return Ok(Value::from(php_array![arguments.clone()]));
        }
        if same(&Value::from("__call"), &reflector.call("getName", &[])?) {
            arguments = this.call("filterPrivateArguments", &[&arguments])?;
            if same(&Value::from(PhpArray::new()), &arguments) {
                continue;
            }
            return php::array_values(&[&arguments]);
        }
        if same(&Value::from(PhpArray::new()), &matched_arguments) {
            continue;
        }
        return Ok(matched_arguments);
    }
    Ok(Value::from(PhpArray::new()))
}

/// `filterPrivateArguments()`.
fn filter_private_arguments(_: &Value, args: &[Value]) -> Outcome {
    let arguments = &args[0];
    php::array_filter(&[
        arguments,
        &php::closure(move |args| {
            let key = &args[0];
            Ok(Value::from(
                !php::str_starts_with(&[key, &Value::from("_")])?.is_truthy(),
            ))
        }),
        &Value::from(2),
    ])
}

/// `hasOnlyOneRequiredArrayParameter()`.
fn has_only_one_required_array_parameter(_: &Value, args: &[Value]) -> Outcome {
    let reflector = &args[0];
    let mut parameters = reflector.call("getParameters", &[])?;
    parameters = php::array_filter(&[
        &parameters,
        &php::closure(move |args| {
            let parameter = &args[0];
            Ok(Value::from(
                !parameter.call("isDefaultValueAvailable", &[])?.is_truthy(),
            ))
        }),
    ])?;
    if !same(&Value::from(1), &php::count(&[&parameters])?) {
        return Ok(Value::from(false));
    }
    let parameter_type = match parameters.item(&Value::from(0))?.call("getType", &[])? {
        Value::Null => Value::Null,
        object => object.call("__toString", &[])?,
    };
    Ok(Value::from(same(&Value::from("array"), &parameter_type)))
}

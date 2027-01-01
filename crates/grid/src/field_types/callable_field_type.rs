//! `CallableFieldType`.
//!
//! Upstream: sylius/grid-bundle/src/Component/FieldTypes/CallableFieldType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\FieldTypes\CallableFieldType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\FieldTypes\FieldTypeInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Component\Grid\DataExtractor\DataExtractorInterface",
            r"Sylius\Component\Grid\Definition\Field",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private DataExtractorInterface $dataExtractor")
        .property("private ContainerInterface $locator")
        .method(
            "__construct(DataExtractorInterface $dataExtractor, ContainerInterface $locator)",
            constructor,
        )
        .method(
            "render(Field $field, mixed $data, array $options): string",
            render,
        )
        .method(
            "private getCallable(array $options): callable",
            get_callable,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("dataExtractor", args[0].clone())?;
    this.set("locator", args[1].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let data = &args[1];
    let options = &args[2];
    if options.has_item(&Value::from("callable"))? == options.has_item(&Value::from("service"))? {
        return Err(php::exception(
            "RuntimeException",
            &[&Value::from(
                "Exactly one of the \"callable\" or \"service\" options must be defined.",
            )],
        )?);
    }
    let mut value = this.get("dataExtractor")?.call("get", &[field, data])?;
    value = php::call_user_func(&[&this.call("getCallable", &[options])?, &value])?;
    if !php::is_scalar(&[&value])?.is_truthy()
        && !value.is_null()
        && (!php::is_object(&[&value])?.is_truthy()
            || !php::method_exists(&[&value, &Value::from("__toString")])?.is_truthy())
    {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\UnexpectedValueException",
            &[&php::sprintf(&[
                &Value::from(
                    "Callable field (name \"%s\") returned value could not be converted to \
                 string.",
                ),
                &field.call("getName", &[])?,
            ])?],
        )?);
    }
    value = php::strval(&value)?;
    if options.item(&Value::from("htmlspecialchars"))?.is_truthy() {
        value = php::htmlspecialchars(&[&value])?;
    }
    Ok(value)
}

/// `getCallable()`.
fn get_callable(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    if options.has_item(&Value::from("callable"))? {
        return options.item(&Value::from("callable"));
    }
    let service_id = options.item(&Value::from("service"))?;
    if !this
        .get("locator")?
        .call("has", &[&service_id])?
        .is_truthy()
    {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from(
                    "Service \"%s\" not found, make sure it is tagged with \
                 \"sylius.grid_field_callable_service\".",
                ),
                &service_id,
            ])?],
        )?);
    }
    let service = this.get("locator")?.call("get", &[&service_id])?;
    if options.has_item(&Value::from("method"))? {
        let method = options.item(&Value::from("method"))?;
        let callable = Value::from(php_array![service.clone(), method.clone()]);
        if !php::is_callable(&[&callable])?.is_truthy() {
            return Err(php::exception(
                "RuntimeException",
                &[&php::sprintf(&[
                    &Value::from("The method \"%s\" is not callable on service \"%s\"."),
                    &method,
                    &service_id,
                ])?],
            )?);
        }
        return Ok(callable);
    }
    if !php::is_callable(&[&service])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("The service \"%s\" is not callable."),
                &service_id,
            ])?],
        )?);
    }
    Ok(service)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefined", &[&Value::from("callable")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("callable"), &Value::from("callable")],
    )?;
    resolver.call("setDefined", &[&Value::from("service")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("service"), &Value::from("string")],
    )?;
    resolver.call("setDefined", &[&Value::from("method")])?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("method"), &Value::from("string")],
    )?;
    resolver.call(
        "setDefault",
        &[&Value::from("htmlspecialchars"), &Value::from(true)],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("htmlspecialchars"), &Value::from("bool")],
    )?;
    Ok(Value::Null)
}

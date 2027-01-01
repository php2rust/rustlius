//! `ValidateProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Validator/State/ValidateProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Validator\State\ValidateProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProviderInterface",
            r"Symfony\Component\Validator\Validator\ValidatorInterface",
        ])
        .property("private ProviderInterface $decorated")
        .property("private ValidatorInterface $validator")
        .method(
            "__construct(ProviderInterface $decorated, ValidatorInterface $validator)",
            constructor,
        )
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("validator", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let mut data = this
        .get("decorated")?
        .call("provide", &[operation, context])?;
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    let form = (match request.clone() {
        Value::Null => Value::Null,
        object => object.get("attributes")?,
    })
    .call("get", &[&Value::from("form")])?;
    let format = match request.clone() {
        Value::Null => Value::Null,
        object => object.call("getRequestFormat", &[])?,
    };
    if data.is_a(r"Symfony\Component\HttpFoundation\Response")
        || !(operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface")
            || operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface"))
        || !(match operation.call("canValidate", &[])? {
            Value::Null => Value::from(true),
            value => value,
        })
        .is_truthy()
    {
        return Ok(data);
    }
    if !same(&Value::from("html"), &format) {
        let validation_groups = match operation
            .call("getValidationContext", &[])?
            .item(&Value::from("groups"))?
        {
            Value::Null => Value::Null,
            value => value,
        };
        let violations = this
            .get("validator")?
            .call("validate", &[&data, &Value::Null, &validation_groups])?;
        if !same(&Value::from(0), &php::count(&[&violations])?) {
            return Err(php::exception(
                r"Sylius\Resource\Symfony\Validator\Exception\ValidationException",
                &[&violations],
            )?);
        }
        return Ok(data);
    }
    if form.is_null() || request.is_null() {
        return Ok(data);
    }
    if !request.call("isMethodSafe", &[])?.is_truthy()
        && form.call("isSubmitted", &[])?.is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        request
            .get("attributes")?
            .call("set", &[&Value::from("is_valid"), &Value::from(true)])?;
        data = form.call("getData", &[])?;
        return Ok(data);
    }
    request
        .get("attributes")?
        .call("set", &[&Value::from("is_valid"), &Value::from(false)])?;
    Ok(data)
}

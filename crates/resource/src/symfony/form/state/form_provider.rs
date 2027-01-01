//! `FormProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Form/State/FormProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Form\State\FormProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProviderInterface",
            r"Sylius\Resource\Symfony\Form\Factory\FormFactoryInterface",
        ])
        .property("private ProviderInterface $decorated")
        .property("private FormFactoryInterface $formFactory")
        .method(
            "__construct(ProviderInterface $decorated, FormFactoryInterface $formFactory)",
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
    this.set("formFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let data = this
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
    if request.is_null() {
        return Ok(data);
    }
    let format = request.call("getRequestFormat", &[])?;
    if data.is_a(r"Symfony\Component\HttpFoundation\Response")
        || operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface")
        || !(operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface")
            || operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface"))
        || !same(&Value::from("html"), &format)
        || operation.call("getFormType", &[])?.is_null()
    {
        return Ok(data);
    }
    let form = this
        .get("formFactory")?
        .call("create", &[operation, context, &data])?;
    form.call("handleRequest", &[&request])?;
    request
        .get("attributes")?
        .call("set", &[&Value::from("form"), &form])?;
    Ok(data)
}

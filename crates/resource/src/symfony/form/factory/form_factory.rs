//! `FormFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Form/Factory/FormFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Form\Factory\FormFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\Form\Factory\FormFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property(r"private \Symfony\Component\Form\FormFactoryInterface $formFactory")
        .setter(
            r"__construct(\Symfony\Component\Form\FormFactoryInterface $formFactory)",
            "formFactory",
        )
        .method(
            "create(Operation $operation, Context $context, mixed $data = null): FormInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let data = &args[2];
    let form_type = operation.call("getFormType", &[])?;
    let form_options = match operation.call("getFormOptions", &[])? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if form_type.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Operation \"%s\" has no configured form type."),
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if same(
        &Value::from("html"),
        &match request.clone() {
            Value::Null => Value::Null,
            object => object.call("getRequestFormat", &[])?,
        },
    ) {
        return this
            .get("formFactory")?
            .call("create", &[&form_type, data, &form_options]);
    }
    this.get("formFactory")?.call(
        "createNamed",
        &[
            &Value::from(""),
            &form_type,
            data,
            &php::array_merge(&[
                &form_options,
                &Value::from(php_array!["csrf_protection" => false]),
            ])?,
        ],
    )
}

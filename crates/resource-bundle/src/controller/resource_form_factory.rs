//! `ResourceFormFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourceFormFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourceFormFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourceFormFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("private FormFactoryInterface $formFactory")
        .setter(
            "__construct(FormFactoryInterface $formFactory)",
            "formFactory",
        )
        .method(
            "create(\
                 RequestConfiguration $requestConfiguration, ResourceInterface $resource): \
                 FormInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let resource = &args[1];
    let form_type = php::strval(&request_configuration.call("getFormType", &[])?)?;
    let form_options = request_configuration.call("getFormOptions", &[])?;
    if request_configuration
        .call("isHtmlRequest", &[])?
        .is_truthy()
    {
        return this
            .get("formFactory")?
            .call("create", &[&form_type, resource, &form_options]);
    }
    this.get("formFactory")?.call(
        "createNamed",
        &[
            &Value::from(""),
            &form_type,
            resource,
            &php::array_merge(&[
                &form_options,
                &Value::from(php_array!["csrf_protection" => false]),
            ])?,
        ],
    )
}

//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/ProductAttribute/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\ProductAttribute\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .import(&[
            r"Sylius\Component\Product\Model\ProductAttributeInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("?string $type = null")
        .method(
            "protected createResource(): ProductAttributeInterface",
            create_resource,
        )
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$type", "LiveProp", &[("fieldName", "type".into())])
        .register();
}

/// `createResource()`.
fn create_resource(this: &Value, _: &[Value]) -> Outcome {
    construct(&this.get("resourceClass")?.text()?, &[])
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("resource")?
        .call("setType", &[&this.get("type")?])?;
    this.get("formFactory")?
        .call("create", &[&this.get("formClass")?, &this.get("resource")?])
}

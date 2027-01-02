//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Zone/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Zone\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Symfony\Component\Form\FormInterface"])
        .property("?string $type = null")
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$type", "LiveProp", &[("fieldName", "type".into())])
        .register();
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("resource")?
        .call("setType", &[&this.get("type")?])?;
    this.get("formFactory")?.call(
        "create",
        &[
            &this.get("formClass")?,
            &this.get("resource")?,
            &Value::from(php_array!["add_build_zone_form_subscriber" => false]),
        ],
    )
}

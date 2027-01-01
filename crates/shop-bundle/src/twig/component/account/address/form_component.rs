//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account/Address/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Account\Address\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Symfony\Component\Form\FormInterface"])
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .attribute("", "AsLiveComponent", &[])
        .register();
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?.call(
        "create",
        &[
            &this.get("formClass")?,
            &this.get("resource")?,
            &Value::from(php_array!["add_build_address_form_subscriber" => false]),
        ],
    )
}

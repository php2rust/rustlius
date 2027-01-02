//! `ShipFormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shipment/ShipFormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Shipment\ShipFormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .property("array $pathParameters = []")
        .method(
            "protected getDataModelValue(): string",
            get_data_model_value,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$pathParameters",
            "ExposeInTemplate",
            &[("0", "path_parameters".into())],
        )
        .register();
}

/// `getDataModelValue()`.
fn get_data_model_value(_: &Value, _: &[Value]) -> Outcome {
    Ok("norender|*".into())
}

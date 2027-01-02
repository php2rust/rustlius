//! `ProductAttributeAutocompleteComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product/ProductAttributeAutocompleteComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Product\ProductAttributeAutocompleteComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_tools::component_tools)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
            r"Symfony\UX\Autocomplete\Checksum\ChecksumCalculator",
        ])
        .property("array $selectedAttributeCodes = []")
        .property("array $excludedAttributeCodes = []")
        .property("protected readonly ChecksumCalculator $checksumCalculator")
        .property("protected readonly ?UrlGeneratorInterface $urlGenerator")
        .method(
            "__construct(\
                 ChecksumCalculator $checksumCalculator, ?UrlGeneratorInterface $urlGenerator = \
                 null)",
            constructor,
        )
        .method("getExtraOptions(): string", get_extra_options)
        .method(
            "hydrateSelectedAttributeCodes(string $value): array",
            hydrate_selected_attribute_codes,
        )
        .method(
            "dehydrateSelectedAttributeCodes(array $value): string",
            dehydrate_selected_attribute_codes,
        )
        .attribute(
            "$selectedAttributeCodes",
            "LiveProp",
            &[
                ("writable", true.into()),
                ("hydrateWith", "hydrateSelectedAttributeCodes".into()),
                ("dehydrateWith", "dehydrateSelectedAttributeCodes".into()),
                ("updateFromParent", true.into()),
            ],
        )
        .attribute(
            "$selectedAttributeCodes",
            "ExposeInTemplate",
            &[("name", "selected_attribute_codes".into())],
        )
        .attribute(
            "$excludedAttributeCodes",
            "LiveProp",
            &[("updateFromParent", true.into())],
        )
        .attribute(
            "getExtraOptions",
            "ExposeInTemplate",
            &[("name", "extra_options".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("checksumCalculator", args[0].clone())?;
    this.set("urlGenerator", args[1].clone())?;
    Ok(Value::Null)
}

/// `getExtraOptions()`.
fn get_extra_options(this: &Value, _: &[Value]) -> Outcome {
    let path = php::rawurldecode(&[&php::strval(&match this.get("urlGenerator")? {
        Value::Null => Value::Null,
        object => object.call(
            "generate",
            &[
                &Value::from("sylius_admin_entity_autocomplete"),
                &Value::from(php_array!["alias" => "sylius_admin_product_attribute"]),
            ],
        )?,
    })?])?;
    php::base64_encode(&[&php::json_encode(&[&Value::from(
        php_array!["attributeCodes" => this.get("excludedAttributeCodes")?, "@checksum" => this.get("checksumCalculator")?.call("calculateForArray", &[&Value::from(php_array!["attributeCodes" => this.get("excludedAttributeCodes")?]), &path])?],
    )])?])
}

/// `hydrateSelectedAttributeCodes()`.
fn hydrate_selected_attribute_codes(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if same(&Value::from(""), value) {
        return Ok(Value::from(PhpArray::new()));
    }
    php::explode(&[&Value::from(","), value])
}

/// `dehydrateSelectedAttributeCodes()`.
fn dehydrate_selected_attribute_codes(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::implode(&[&Value::from(","), value])
}

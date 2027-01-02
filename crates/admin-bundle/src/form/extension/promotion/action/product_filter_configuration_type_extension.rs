//! `ProductFilterConfigurationTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Action/ProductFilterConfigurationTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Extension\Promotion\Action\ProductFilterConfigurationTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly DataTransformerInterface $productsToCodesTransformer")
        .method(
            "__construct(DataTransformerInterface $productsToCodesTransformer)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productsToCodesTransformer", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("products"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\ProductAutocompleteType"), &Value::from(php_array!["label" => "sylius.form.promotion_filter.products", "multiple" => true])])?.call("get", &[&Value::from("products")])?.call("addModelTransformer", &[&this.get("productsToCodesTransformer")?])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\CoreBundle\Form\Type\Promotion\Filter\ProductFilterConfigurationType"
    ]))
}

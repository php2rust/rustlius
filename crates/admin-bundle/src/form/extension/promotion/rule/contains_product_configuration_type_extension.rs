//! `ContainsProductConfigurationTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/Promotion/Rule/ContainsProductConfigurationTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Extension\Promotion\Rule\ContainsProductConfigurationTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly ProductRepositoryInterface $productRepository")
        .method(
            "__construct(ProductRepositoryInterface $productRepository)",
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
    this.set("productRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("product_code"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\ProductAutocompleteType"), &Value::from(php_array!["label" => "sylius.form.promotion_action.add_product_configuration.product"])])?.call("get", &[&Value::from("product_code")])?.call("addModelTransformer", &[&construct(r"Symfony\Component\Form\ReversedTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&this.get("productRepository")?, &Value::from("code")])?])?])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\CoreBundle\Form\Type\Promotion\Rule\ContainsProductConfigurationType"
    ]))
}

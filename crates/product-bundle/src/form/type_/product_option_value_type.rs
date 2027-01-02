//! `ProductOptionValueType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductOptionValueType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueTranslationType", "label" => "sylius.form.option.name"])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_option_value".into())
}

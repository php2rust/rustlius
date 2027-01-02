//! `ProductAttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductAttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductAttributeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("add", &[&Value::from("position"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.product_attribute.position", "invalid_message" => "sylius.product_attribute.invalid"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_attribute".into())
}

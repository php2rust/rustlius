//! `ProductAssociationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductAssociationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductAssociationType";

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
    builder.call("add", &[&Value::from("type"), &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductAssociationTypeChoiceType"), &Value::from(php_array!["label" => "sylius.form.product_association.type"])])?.call("add", &[&Value::from("product"), &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductChoiceType"), &Value::from(php_array!["label" => "sylius.form.product_association.product", "property_path" => "associatedProducts", "multiple" => true])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_association".into())
}

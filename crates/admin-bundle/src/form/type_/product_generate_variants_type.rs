//! `ProductGenerateVariantsType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ProductGenerateVariantsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ProductGenerateVariantsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("variants"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantGenerationType", "allow_add" => false, "allow_delete" => true, "by_reference" => false, "label" => false, "button_delete_options" => Value::from(php_array!["label" => false])])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ProductBundle\Form\Type\ProductGenerateVariantsType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_product_generate_variants".into())
}

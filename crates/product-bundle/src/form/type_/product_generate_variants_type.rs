//! `ProductGenerateVariantsType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductGenerateVariantsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductGenerateVariantsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\EventDispatcher\EventSubscriberInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private EventSubscriberInterface $generateProductVariantsSubscriber")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, EventSubscriberInterface \
                 $generateProductVariantsSubscriber)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generateProductVariantsSubscriber", args[2].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("variants"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantGenerationType", "allow_add" => false, "allow_delete" => true, "by_reference" => false])])?.call("addEventSubscriber", &[&this.get("generateProductVariantsSubscriber")?])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_generate_variants".into())
}

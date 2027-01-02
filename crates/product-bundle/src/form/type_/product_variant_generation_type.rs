//! `ProductVariantGenerationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductVariantGenerationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantGenerationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder
        .call(
            "add",
            &[
                &Value::from("name"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(
                    php_array!["required" => false, "label" => "sylius.form.variant.name"],
                ),
            ],
        )?
        .call(
            "addEventSubscriber",
            &[&construct(
                r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber",
                &[],
            )?],
        )?;
    builder.call(
        "addEventSubscriber",
        &[&construct(
            r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\BuildProductVariantFormSubscriber",
            &[&builder.call("getFormFactory", &[])?, &Value::from(true)],
        )?],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("constraints"),
            &Value::from(php_array![construct(
                r"Symfony\Component\Validator\Constraints\Valid",
                &[]
            )?]),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_variant_generation".into())
}

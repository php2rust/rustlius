//! `ProductVariantChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductVariantChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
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
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addViewTransformer",
            &[
                &construct(
                    r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer",
                    &[],
                )?,
                &Value::from(true),
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => php::lazy_option(move |args| { let options = &args[0];
options.item(&Value::from("product"))?.call("getVariants", &[])
 }), "choice_value" => "code", "choice_label" => php::closure(move |args| { let variant = &args[0];
Ok(match variant.call("getName", &[])? { Value::Null => variant.call("getDescriptor", &[])?, value => value })
 }), "choice_translation_domain" => false, "multiple" => false, "expanded" => true])])?.call("setRequired", &[&Value::from(php_array!["product"])])?.call("setAllowedTypes", &[&Value::from("product"), &Value::from(r"Sylius\Component\Product\Model\ProductInterface")])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_variant_choice".into())
}

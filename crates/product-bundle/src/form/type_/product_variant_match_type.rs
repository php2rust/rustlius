//! `ProductVariantMatchType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductVariantMatchType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantMatchType";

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
    builder.call("addModelTransformer", &[&construct(r"Sylius\Bundle\ProductBundle\Form\DataTransformer\ProductVariantToProductOptionsTransformer", &[&options.item(&Value::from("product"))?])?])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["entries" => php::lazy_option(move |args| { let options = &args[0];
let product = options.item(&Value::from("product"))?;
product.call("getOptions", &[])
 }), "entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueChoiceType", "entry_name" => php::closure(move |args| { let product_option = &args[0];
product_option.call("getCode", &[])
 }), "entry_options" => php::lazy_option(move |args| { let options = &args[0];
Ok({ let options = options.clone(); php::closure(move |args| { let product_option = &args[0];
Ok(Value::from(php_array!["label" => product_option.call("getName", &[])?, "option" => product_option.clone(), "only_available_values" => true, "product" => options.item(&Value::from("product"))?]))
 }) })
 })])])?.call("setRequired", &[&Value::from("product")])?.call("setAllowedTypes", &[&Value::from("product"), &Value::from(r"Sylius\Component\Product\Model\ProductInterface")])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Form\Type\FixedCollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_variant_match".into())
}

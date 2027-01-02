//! `ProductAssociationsType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ProductAssociationsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ProductAssociationsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property(
            "private readonly DataTransformerInterface $productsToProductAssociationsTransformer",
        )
        .method(
            "__construct(DataTransformerInterface $productsToProductAssociationsTransformer)",
            constructor,
        )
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

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productsToProductAssociationsTransformer", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("resetModelTransformers", &[])?;
    builder.call(
        "addModelTransformer",
        &[&this.get("productsToProductAssociationsTransformer")?],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["entry_type" => r"Sylius\Bundle\AdminBundle\Form\Type\ProductAutocompleteType", "entry_options" => php::closure(move |args| { let product_association_type = &args[0];
Ok(Value::from(php_array!["label" => product_association_type.call("getName", &[])?, "multiple" => true]))
 })])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ProductBundle\Form\Type\ProductAssociationsType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_product_associations".into())
}

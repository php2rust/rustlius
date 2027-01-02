//! `ForVariantsScopeConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CatalogPromotionScope/ForVariantsScopeConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Form\Type\CatalogPromotionScope\ForVariantsScopeConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly DataTransformerInterface $productVariantsToCodesTransformer")
        .method(
            "__construct(DataTransformerInterface $productVariantsToCodesTransformer)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantsToCodesTransformer", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("variants"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\ProductVariantAutocompleteType"), &Value::from(php_array!["label" => "sylius.ui.variants", "multiple" => true, "required" => false])])?.call("get", &[&Value::from("variants")])?.call("addModelTransformer", &[&this.get("productVariantsToCodesTransformer")?])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\CatalogPromotionScope\ForVariantsScopeConfigurationType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_catalog_promotion_scope_variant_configuration".into())
}

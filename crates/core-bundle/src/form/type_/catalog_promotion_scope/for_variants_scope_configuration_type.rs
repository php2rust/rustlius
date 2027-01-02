//! `ForVariantsScopeConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/CatalogPromotionScope/ForVariantsScopeConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Type\CatalogPromotionScope\ForVariantsScopeConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private DataTransformerInterface $productVariantsToCodesTransformer")
        .method(
            "__construct(DataTransformerInterface $productVariantsToCodesTransformer)",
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
    this.set("productVariantsToCodesTransformer", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("variants"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.ui.variants", "multiple" => true, "required" => false, "choice_name" => "descriptor", "choice_value" => "code", "resource" => "sylius.product_variant"])])?;
    builder.call("get", &[&Value::from("variants")])?.call(
        "addModelTransformer",
        &[&this.get("productVariantsToCodesTransformer")?],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_catalog_promotion_scope_variant_configuration".into())
}

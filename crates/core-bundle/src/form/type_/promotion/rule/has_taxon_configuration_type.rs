//! `HasTaxonConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Rule/HasTaxonConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Type\Promotion\Rule\HasTaxonConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private DataTransformerInterface $taxonsToCodesTransformer")
        .method(
            "__construct(DataTransformerInterface $taxonsToCodesTransformer)",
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
    this.set("taxonsToCodesTransformer", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("taxons"), &Value::from(r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.form.promotion_rule.has_taxon.taxons", "multiple" => true])])?;
    builder.call("get", &[&Value::from("taxons")])?.call(
        "addModelTransformer",
        &[&this.get("taxonsToCodesTransformer")?],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_rule_has_taxon_configuration".into())
}

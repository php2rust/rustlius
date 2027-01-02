//! `TaxonTranslationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Form/Type/TaxonTranslationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonTranslationType";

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
    builder
        .call(
            "add",
            &[
                &Value::from("name"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.taxon.name"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("slug"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.taxon.slug"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("description"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextareaType"),
                &Value::from(
                    php_array!["required" => false, "label" => "sylius.form.taxon.description"],
                ),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_taxon_translation".into())
}

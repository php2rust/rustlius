//! `ProductTaxonAutocompleteChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Taxon/ProductTaxonAutocompleteChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Type\Taxon\ProductTaxonAutocompleteChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private FactoryInterface $productTaxonFactory")
        .property("private RepositoryInterface $productTaxonRepository")
        .method(
            "__construct(\
                 FactoryInterface $productTaxonFactory, RepositoryInterface \
                 $productTaxonRepository)",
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
    this.set("productTaxonFactory", args[0].clone())?;
    this.set("productTaxonRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\RecursiveTransformer",
                &[&construct(
                    r"Sylius\Bundle\CoreBundle\Form\DataTransformer\ProductTaxonToTaxonTransformer",
                    &[
                        &this.get("productTaxonFactory")?,
                        &this.get("productTaxonRepository")?,
                        &options.item(&Value::from("product"))?,
                    ],
                )?],
            )?],
        )?;
    }
    if !options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Sylius\Bundle\CoreBundle\Form\DataTransformer\ProductTaxonToTaxonTransformer",
                &[
                    &this.get("productTaxonFactory")?,
                    &this.get("productTaxonRepository")?,
                    &options.item(&Value::from("product"))?,
                ],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["resource" => "sylius.taxon", "choice_name" => "name", "choice_value" => "code"])])?;
    resolver
        .call("setRequired", &[&Value::from("product")])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("product"),
                &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
            ],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceAutocompleteChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_taxon_autocomplete_choice".into())
}

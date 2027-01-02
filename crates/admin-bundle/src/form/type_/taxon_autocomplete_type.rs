//! `TaxonAutocompleteType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/TaxonAutocompleteType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\TaxonAutocompleteType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .property("private readonly string $taxonClass")
        .method("__construct(string $taxonClass)", constructor)
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .attribute(
            "",
            "AsEntityAutocompleteField",
            &[
                ("alias", "sylius_admin_taxon".into()),
                ("route", "sylius_admin_entity_autocomplete".into()),
            ],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(php_array!["class" => this.get("taxonClass")?])],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("choice_label"),
            &php::lazy_option(move |args| {
                let options = &args[0];
                Ok(
                    match options
                        .item(&Value::from("extra_options"))?
                        .item(&Value::from("choice_label"))?
                    {
                        Value::Null => "fullname".into(),
                        value => value,
                    },
                )
            }),
        ],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("extra_options"), &Value::from("array")],
    )?;
    resolver.call(
        "addNormalizer",
        &[
            &Value::from("filter_query"),
            &php::closure(move |args| {
                let options = &args[0];
                let filter_query = &args[1];
                let extra_options = options.item(&Value::from("extra_options"))?;
                let excluded_codes =
                    match extra_options.item(&Value::from("excluded_taxon_codes"))? {
                        Value::Null => Value::from(PhpArray::new()),
                        value => value,
                    };
                if !excluded_codes.is_truthy() {
                    return Ok(filter_query.clone());
                }
                Ok({
                    let filter_query = filter_query.clone();
                    let excluded_codes = excluded_codes.clone();
                    php::closure(move |args| {
                        let query_builder = &args[0];
                        let query = &args[1];
                        let repository = &args[2];
                        if !filter_query.is_null() {
                            filter_query.run(&[query_builder, query, repository])?;
                        }
                        query_builder
                            .call(
                                "andWhere",
                                &[&Value::from("entity.code NOT IN (:excluded_codes)")],
                            )?
                            .call(
                                "setParameter",
                                &[&Value::from("excluded_codes"), &excluded_codes],
                            )?;
                        Ok(Value::Null)
                    })
                })
            }),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_taxon_autocomplete".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AdminBundle\Form\Type\TranslatableAutocompleteType".into())
}

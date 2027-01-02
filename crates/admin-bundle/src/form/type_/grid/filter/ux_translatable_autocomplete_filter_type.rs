//! `UxTranslatableAutocompleteFilterType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/Grid/Filter/UxTranslatableAutocompleteFilterType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Form\Type\Grid\Filter\UxTranslatableAutocompleteFilterType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .attribute(
            "",
            "AsEntityAutocompleteField",
            &[
                (
                    "alias",
                    "sylius_admin_grid_filter_translatable_autocomplete".into(),
                ),
                ("route", "sylius_admin_entity_autocomplete".into()),
            ],
        )
        .register();
}

/// `configureOptions()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setRequired", &[&Value::from("extra_options")])?
        .call(
            "setNormalizer",
            &[
                &Value::from("extra_options"),
                &php::closure(move |args| {
                    let extra_options = &args[1];
                    if !extra_options.has_item(&Value::from("class"))? {
                        return Err(php::exception(
                            r"Symfony\Component\OptionsResolver\Exception\MissingOptionsException",
                            &[&Value::from(
                                "Missing node \"class\" within the \"extra_options\" option.",
                            )],
                        )?);
                    }
                    Ok(extra_options.clone())
                }),
            ],
        )?
        .call(
            "setDefault",
            &[
                &Value::from("class"),
                &php::lazy_option(move |args| {
                    let options = &args[0];
                    Ok(
                        match options
                            .item(&Value::from("extra_options"))?
                            .item(&Value::from("class"))?
                        {
                            Value::Null => "".into(),
                            value => value,
                        },
                    )
                }),
            ],
        )?
        .call(
            "setDefault",
            &[
                &Value::from("choice_label"),
                &php::lazy_option_with_previous(move |args| {
                    let options = &args[0];
                    let label = &args[1];
                    Ok(
                        match options
                            .item(&Value::from("extra_options"))?
                            .item(&Value::from("choice_label"))?
                        {
                            Value::Null => label.clone(),
                            value => value,
                        },
                    )
                }),
            ],
        )?
        .call(
            "setDefault",
            &[
                &Value::from("entity_fields"),
                &php::lazy_option_with_previous(move |args| {
                    let options = &args[0];
                    let entity_fields = &args[1];
                    let extra_options = options.item(&Value::from("extra_options"))?;
                    if !php::array_key_exists(&[&Value::from("entity_fields"), &extra_options])?
                        .is_truthy()
                    {
                        return Ok(entity_fields.clone());
                    }
                    extra_options.item(&Value::from("entity_fields"))
                }),
            ],
        )?
        .call(
            "setDefault",
            &[
                &Value::from("translation_fields"),
                &php::lazy_option_with_previous(move |args| {
                    let options = &args[0];
                    let translation_fields = &args[1];
                    Ok(
                        match options
                            .item(&Value::from("extra_options"))?
                            .item(&Value::from("translation_fields"))?
                        {
                            Value::Null => translation_fields.clone(),
                            value => value,
                        },
                    )
                }),
            ],
        )?
        .call(
            "setDefault",
            &[
                &Value::from("locale_code"),
                &php::lazy_option_with_previous(move |args| {
                    let options = &args[0];
                    let locale_code = &args[1];
                    Ok(
                        match options
                            .item(&Value::from("extra_options"))?
                            .item(&Value::from("locale_code"))?
                        {
                            Value::Null => locale_code.clone(),
                            value => value,
                        },
                    )
                }),
            ],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AdminBundle\Form\Type\TranslatableAutocompleteType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_ux_translatable_autocomplete".into())
}

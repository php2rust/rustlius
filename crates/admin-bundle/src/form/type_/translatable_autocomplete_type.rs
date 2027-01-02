//! `TranslatableAutocompleteType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/TranslatableAutocompleteType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\TranslatableAutocompleteType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Doctrine\ORM\Query\Expr",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Symfony\Component\OptionsResolver\Options",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly LocaleContextInterface $localeContext")
        .method(
            "__construct(LocaleContextInterface $localeContext)",
            constructor,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .method(
            "private normalizeFilterQuery(Options $options, ?callable $filterQuery): callable",
            normalize_filter_query,
        )
        .method(
            "private static getComparisons(Expr $expr, array $fields): iterable",
            get_comparisons,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefault",
        &[
            &Value::from("choice_label"),
            &php::lazy_option_with_previous(move |args| {
                let options = &args[0];
                let previous_value = &args[1];
                Ok(
                    match options
                        .item(&Value::from("extra_options"))?
                        .item(&Value::from("choice_label"))?
                    {
                        Value::Null => previous_value.clone(),
                        value => value,
                    },
                )
            }),
        ],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("choice_value"),
            &php::lazy_option_with_previous(move |args| {
                let options = &args[0];
                let previous_value = &args[1];
                Ok(
                    match options
                        .item(&Value::from("extra_options"))?
                        .item(&Value::from("choice_value"))?
                    {
                        Value::Null => previous_value.clone(),
                        value => value,
                    },
                )
            }),
        ],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("entity_fields"),
            &php::lazy_option(move |args| {
                let options = &args[0];
                Ok(
                    match options
                        .item(&Value::from("extra_options"))?
                        .item(&Value::from("entity_fields"))?
                    {
                        Value::Null => Value::from(php_array!["code"]),
                        value => value,
                    },
                )
            }),
        ],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("entity_fields"),
            &Value::from(php_array!["array", "null"]),
        ],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("entity_fields"),
            &php::closure(move |args| {
                let entity_fields = &args[1];
                php::array_map(&[
                    &php::closure(move |args| {
                        let field = &args[0];
                        php::concat(&[&Value::from("entity"), &Value::from("."), field])
                    }),
                    &match entity_fields.clone() {
                        Value::Null => Value::from(PhpArray::new()),
                        value => value,
                    },
                ])
            }),
        ],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("translation_fields"),
            &php::lazy_option(move |args| {
                let options = &args[0];
                Ok(
                    match options
                        .item(&Value::from("extra_options"))?
                        .item(&Value::from("translation_fields"))?
                    {
                        Value::Null => Value::from(php_array!["name"]),
                        value => value,
                    },
                )
            }),
        ],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("translation_fields"), &Value::from("array")],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("translation_fields"),
            &php::closure(move |args| {
                let translation_fields = &args[1];
                php::array_map(&[
                    &php::closure(move |args| {
                        let field = &args[0];
                        php::concat(&[&Value::from("translation"), &Value::from("."), field])
                    }),
                    translation_fields,
                ])
            }),
        ],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("locale_code"),
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
        ],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("locale_code"),
            &Value::from(php_array!["string", "null"]),
        ],
    )?;
    resolver.call("setDefault", &[&Value::from("filter_query"), &Value::Null])?;
    resolver.call(
        "setNormalizer",
        &[&Value::from("filter_query"), &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let options = &args[0];
                let filter_query = &args[1];
                this.call("normalizeFilterQuery", &[options, filter_query])
            })
        }],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_translatable_autocomplete".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\UX\Autocomplete\Form\BaseEntityAutocompleteType".into())
}

/// `normalizeFilterQuery()`.
fn normalize_filter_query(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let filter_query = &args[1];
    Ok({
        let this = this.clone();
        let options = options.clone();
        let filter_query = filter_query.clone();
        php::closure(move |args| {
            let this = &this;
            let builder = &args[0];
            let query = &args[1];
            let repository = &args[2];
            let expr = builder.call("expr", &[])?;
            let entity_conditions = this.call(
                "getComparisons",
                &[&expr, &options.item(&Value::from("entity_fields"))?],
            )?;
            let translation_conditions = this.call(
                "getComparisons",
                &[&expr, &options.item(&Value::from("translation_fields"))?],
            )?;
            builder
                .call(
                    "leftJoin",
                    &[
                        &php::sprintf(&[&Value::from("%s.translations"), &Value::from("entity")])?,
                        &Value::from("translation"),
                        &Value::from("WITH"),
                        &php::sprintf(&[
                            &Value::from("%s.locale = :locale"),
                            &Value::from("translation"),
                        ])?,
                    ],
                )?
                .call(
                    "andWhere",
                    &[&expr.call(
                        "orX",
                        &php::values(&php::array_merge(&[
                            &php::to_array(&entity_conditions)?,
                            &php::to_array(&translation_conditions)?,
                        ])?)?
                        .iter()
                        .collect::<Vec<_>>(),
                    )?],
                )?
                .call(
                    "setParameter",
                    &[
                        &Value::from("locale"),
                        &options.item(&Value::from("locale_code"))?,
                    ],
                )?
                .call(
                    "setParameter",
                    &[
                        &Value::from("query"),
                        &php::concat(&[&Value::from("%"), query, &Value::from("%")])?,
                    ],
                )?;
            if !filter_query.is_null() {
                filter_query.run(&[builder, query, repository])?;
            }
            Ok(Value::Null)
        })
    })
}

/// `getComparisons()`.
fn get_comparisons(_: &Value, args: &[Value]) -> Outcome {
    let expr = &args[0];
    let fields = &args[1];
    let mut yielded = Value::from(PhpArray::new());
    for (_, field) in fields.pairs()? {
        php::assign(
            &mut yielded,
            &[None],
            expr.call(
                "like",
                &[
                    &php::strval(&expr.call("lower", &[&field])?)?,
                    &Value::from("LOWER(:query)"),
                ],
            )?,
        )?;
    }
    Ok(yielded)
}

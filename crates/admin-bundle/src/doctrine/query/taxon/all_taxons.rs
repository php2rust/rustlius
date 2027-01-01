//! `AllTaxons`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine/Query/Taxon/AllTaxons.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Doctrine\Query\Taxon\AllTaxons";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Doctrine\Query\Taxon\AllTaxonsInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
        ])
        .property("private readonly EntityManagerInterface $entityManager")
        .property("private readonly LocaleContextInterface $localeContext")
        .property("private readonly TranslationLocaleProviderInterface $translationLocaleProvider")
        .method(
            "__construct(\
                 EntityManagerInterface $entityManager, LocaleContextInterface $localeContext, \
                 TranslationLocaleProviderInterface $translationLocaleProvider)",
            constructor,
        )
        .method("getArrayResult(): array", get_array_result)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityManager", args[0].clone())?;
    this.set("localeContext", args[1].clone())?;
    this.set("translationLocaleProvider", args[2].clone())?;
    Ok(Value::Null)
}

/// `getArrayResult()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn get_array_result(this: &Value, _: &[Value]) -> Outcome {
    let mut current_locale = Value::Null;
    let fallback_locale = this
        .get("translationLocaleProvider")?
        .call("getDefaultLocaleCode", &[])?;
    match php::attempt(|| {
        current_locale = this.get("localeContext")?.call("getLocaleCode", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Locale\Context\LocaleNotFoundException"],
            ) =>
        {
            current_locale = fallback_locale.clone();
        }
        Err(thrown) => return Err(thrown),
    }
    let query_builder = this
        .get("entityManager")?
        .call("getConnection", &[])?
        .call("createQueryBuilder", &[])?;
    query_builder
        .call(
            "select",
            &[
                &Value::from("taxon.id as id"),
                &Value::from("taxon.tree_root as tree_root"),
                &Value::from("taxon.parent_id as parent_id"),
                &Value::from("taxon.code as code"),
                &Value::from("taxon.tree_left as tree_left"),
                &Value::from("taxon.tree_right as tree_right"),
                &Value::from("taxon.tree_level as tree_level"),
                &Value::from("taxon.position as position"),
                &Value::from("taxon.enabled as enabled"),
                &Value::from(
                    "COALESCE(current_translation.name, fallback_translation.name) as name",
                ),
            ],
        )?
        .call(
            "from",
            &[&Value::from("sylius_taxon"), &Value::from("taxon")],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("taxon"),
                &Value::from("sylius_taxon_translation"),
                &Value::from("current_translation"),
                &php::strval(&query_builder.call("expr", &[])?.call(
                    "and",
                    &[
                        &query_builder.call("expr", &[])?.call(
                            "eq",
                            &[
                                &Value::from("current_translation.translatable_id"),
                                &Value::from("taxon.id"),
                            ],
                        )?,
                        &query_builder.call("expr", &[])?.call(
                            "eq",
                            &[
                                &Value::from("current_translation.locale"),
                                &Value::from(":currentLocale"),
                            ],
                        )?,
                    ],
                )?)?,
            ],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("taxon"),
                &Value::from("sylius_taxon_translation"),
                &Value::from("fallback_translation"),
                &php::strval(&query_builder.call("expr", &[])?.call(
                    "and",
                    &[
                        &query_builder.call("expr", &[])?.call(
                            "eq",
                            &[
                                &Value::from("fallback_translation.translatable_id"),
                                &Value::from("taxon.id"),
                            ],
                        )?,
                        &query_builder.call("expr", &[])?.call(
                            "eq",
                            &[
                                &Value::from("fallback_translation.locale"),
                                &Value::from(":fallbackLocale"),
                            ],
                        )?,
                    ],
                )?)?,
            ],
        )?
        .call(
            "orderBy",
            &[&Value::from("taxon.tree_level"), &Value::from("DESC")],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("taxon.position"), &Value::from("ASC")],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("currentLocale"),
                &current_locale,
                &Value::from("string"),
            ],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("fallbackLocale"),
                &fallback_locale,
                &Value::from("string"),
            ],
        )?;
    query_builder
        .call("executeQuery", &[])?
        .call("fetchAllAssociative", &[])
}

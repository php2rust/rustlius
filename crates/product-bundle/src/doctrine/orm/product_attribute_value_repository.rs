//! `ProductAttributeValueRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductAttributeValueRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductAttributeValueRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[
            r"Sylius\Component\Product\Repository\ProductAttributeValueRepositoryInterface",
            r"Sylius\Component\Attribute\Repository\AttributeValueRepositoryInterface",
        ])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "findByJsonChoiceKey(string $choiceKey): array",
            find_by_json_choice_key,
        )
        .method(
            "createByProductCodeAndLocaleQueryBuilder(\
                 string $productCode, string $localeCode, ?string $fallbackLocaleCode = null, \
                 ?string $defaultLocaleCode = null): QueryBuilder",
            create_by_product_code_and_locale_query_builder,
        )
        .register();
}

/// `findByJsonChoiceKey()`.
fn find_by_json_choice_key(this: &Value, args: &[Value]) -> Outcome {
    let choice_key = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&Value::from("CAST(o.json AS text) LIKE :key")],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("key"),
                &php::concat(&[&Value::from("%\""), choice_key, &Value::from("\"%")])?,
            ],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `createByProductCodeAndLocaleQueryBuilder()`.
fn create_by_product_code_and_locale_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let product_code = &args[0];
    let locale_code = &args[1];
    let fallback_locale_code = &args[2];
    let default_locale_code = &args[3];
    let mut acceptable_locale_codes = Value::from(php_array![locale_code.clone()]);
    if !fallback_locale_code.is_null() {
        php::assign(
            &mut acceptable_locale_codes,
            &[None],
            fallback_locale_code.clone(),
        )?;
    }
    if !default_locale_code.is_null()
        && ops::less(
            &Value::from(1),
            &php::array_count_values(&[&acceptable_locale_codes])?.item(locale_code)?,
        )
    {
        php::assign(
            &mut acceptable_locale_codes,
            &[None],
            default_locale_code.clone(),
        )?;
    }
    let sub_query = this
        .call("createQueryBuilder", &[&Value::from("s")])?
        .call("select", &[&Value::from("IDENTITY(s.attribute)")])?
        .call(
            "innerJoin",
            &[&Value::from("s.subject"), &Value::from("subject")],
        )?
        .call("andWhere", &[&Value::from("subject.code = :code")])?
        .call("andWhere", &[&Value::from("s.localeCode = :locale")])?;
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    query_builder
        .call(
            "innerJoin",
            &[&Value::from("o.subject"), &Value::from("product")],
        )?
        .call(
            "innerJoin",
            &[&Value::from("o.attribute"), &Value::from("attribute")],
        )?
        .call("andWhere", &[&Value::from("product.code = :code")])?
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "orX",
                &[
                    &query_builder.call("expr", &[])?.call(
                        "in",
                        &[&Value::from("o.localeCode"), &acceptable_locale_codes],
                    )?,
                    &query_builder
                        .call("expr", &[])?
                        .call("isNull", &[&Value::from("o.localeCode")])?,
                ],
            )?],
        )?
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "orX",
                &[
                    &Value::from("o.localeCode = :locale"),
                    &query_builder.call("expr", &[])?.call(
                        "notIn",
                        &[
                            &Value::from("attribute.id"),
                            &sub_query.call("getDQL", &[])?,
                        ],
                    )?,
                ],
            )?],
        )?
        .call(
            "orderBy",
            &[&Value::from("attribute.position"), &Value::from("ASC")],
        )?
        .call("setParameter", &[&Value::from("code"), product_code])?
        .call("setParameter", &[&Value::from("locale"), locale_code])
}

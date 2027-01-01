//! `TaxonRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Doctrine/ORM/TaxonRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxonomyBundle\Doctrine\ORM\TaxonRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
        ])
        .method(
            "findChildren(string $parentCode, ?string $locale = null): array",
            find_children,
        )
        .method(
            "findChildrenByChannelMenuTaxon(\
                 ?TaxonInterface $menuTaxon = null, ?string $locale = null): array",
            find_children_by_channel_menu_taxon,
        )
        .method(
            "findOneBySlug(string $slug, string $locale): ?TaxonInterface",
            find_one_by_slug,
        )
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method("findRootNodes(): array", find_root_nodes)
        .method("findHydratedRootNodes(): array", find_hydrated_root_nodes)
        .method(
            "findByNamePart(\
                 string $phrase, ?string $locale = null, ?int $limit = null, ?array $excludes = \
                 null): array",
            find_by_name_part,
        )
        .method(
            "createListQueryBuilder(): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "protected createTranslationBasedQueryBuilder(?string $locale): QueryBuilder",
            create_translation_based_query_builder,
        )
        .register();
}

/// `findChildren()`.
fn find_children(this: &Value, args: &[Value]) -> Outcome {
    let parent_code = &args[0];
    let locale = &args[1];
    this.call("createTranslationBasedQueryBuilder", &[locale])?
        .call("addSelect", &[&Value::from("child")])?
        .call(
            "innerJoin",
            &[&Value::from("o.parent"), &Value::from("parent")],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.children"), &Value::from("child")],
        )?
        .call("andWhere", &[&Value::from("parent.code = :parentCode")])?
        .call("addOrderBy", &[&Value::from("o.position")])?
        .call("setParameter", &[&Value::from("parentCode"), parent_code])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findChildrenByChannelMenuTaxon()`.
fn find_children_by_channel_menu_taxon(this: &Value, args: &[Value]) -> Outcome {
    let menu_taxon = &args[0];
    let locale = &args[1];
    let hydration_query = this
        .call("createTranslationBasedQueryBuilder", &[locale])?
        .call("addSelect", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("oc")])?
        .call(
            "leftJoin",
            &[&Value::from("o.children"), &Value::from("oc")],
        )?;
    if !menu_taxon.is_null() {
        hydration_query
            .call("andWhere", &[&Value::from("o.root = :root")])?
            .call("setParameter", &[&Value::from("root"), menu_taxon])?;
    }
    hydration_query
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    this.call("createTranslationBasedQueryBuilder", &[locale])?
        .call("addSelect", &[&Value::from("child")])?
        .call(
            "innerJoin",
            &[&Value::from("o.parent"), &Value::from("parent")],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.children"), &Value::from("child")],
        )?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("andWhere", &[&Value::from("parent.code = :parentCode")])?
        .call("addOrderBy", &[&Value::from("o.position")])?
        .call(
            "setParameter",
            &[
                &Value::from("parentCode"),
                &if menu_taxon.is_null() {
                    "category".into()
                } else {
                    menu_taxon.call("getCode", &[])?
                },
            ],
        )?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneBySlug()`.
fn find_one_by_slug(this: &Value, args: &[Value]) -> Outcome {
    let slug = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("andWhere", &[&Value::from("translation.slug = :slug")])?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("setParameter", &[&Value::from("slug"), slug])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call("andWhere", &[&Value::from("translation.name = :name")])?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("setParameter", &[&Value::from("name"), name])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findRootNodes()`.
fn find_root_nodes(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.parent IS NULL")])?
        .call("addOrderBy", &[&Value::from("o.position")])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findHydratedRootNodes()`.
fn find_hydrated_root_nodes(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from(php_array!["o", "oc", "ot"])])?
        .call(
            "leftJoin",
            &[&Value::from("o.children"), &Value::from("oc")],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.translations"), &Value::from("ot")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    this.call("findRootNodes", &[])
}

/// `findByNamePart()`.
fn find_by_name_part(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let limit = &args[2];
    let excludes = &args[3];
    let subquery_builder = this
        .call("createQueryBuilder", &[&Value::from("sq")])?
        .call(
            "innerJoin",
            &[
                &Value::from("sq.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.name LIKE :name"),
            ],
        )?
        .call("groupBy", &[&Value::from("sq.id")])?
        .call("addGroupBy", &[&Value::from("translation.translatable")])?
        .call(
            "orderBy",
            &[
                &Value::from("translation.translatable"),
                &Value::from("DESC"),
            ],
        )?;
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    if !excludes.is_null() {
        query_builder
            .call(
                "andWhere",
                &[&query_builder.call("expr", &[])?.call(
                    "notIn",
                    &[&Value::from("o.code"), &Value::from(":excludes")],
                )?],
            )?
            .call("setParameter", &[&Value::from("excludes"), excludes])?;
    }
    let results = query_builder
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "in",
                &[&Value::from("o"), &subquery_builder.call("getDQL", &[])?],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("name"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    for (_, result) in results.pairs()? {
        result.call(
            "setFallbackLocale",
            &[&php::array_key_first(&[&result
                .call("getTranslations", &[])?
                .call("toArray", &[])?])?],
        )?;
    }
    Ok(results)
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?.call(
        "leftJoin",
        &[&Value::from("o.translations"), &Value::from("translation")],
    )
}

/// `createTranslationBasedQueryBuilder()`.
fn create_translation_based_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "leftJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?;
    if !locale.is_null() {
        query_builder
            .call("andWhere", &[&Value::from("translation.locale = :locale")])?
            .call("setParameter", &[&Value::from("locale"), locale])?;
    }
    Ok(query_builder)
}

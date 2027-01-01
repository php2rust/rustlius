//! `ProductRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ProductRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"Doctrine\ORM\QueryBuilder",
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Model\TaxonInterface",
        ])
        .property("protected AssociationHydrator $associationHydrator")
        .method(
            "__construct(EntityManagerInterface $entityManager, ClassMetadata $class)",
            constructor,
        )
        .method(
            "createListQueryBuilder(string $locale, mixed $taxonId = null): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "createShopListQueryBuilder(\
                 ChannelInterface $channel, TaxonInterface $taxon, string $locale, array \
                 $sorting = [], bool $includeAllDescendants = false): QueryBuilder",
            create_shop_list_query_builder,
        )
        .method(
            "findLatestByChannel(ChannelInterface $channel, string $locale, int $count): array",
            find_latest_by_channel,
        )
        .method(
            "findOneByChannelAndSlug(\
                 ChannelInterface $channel, string $locale, string $slug): ?ProductInterface",
            find_one_by_channel_and_slug,
        )
        .method(
            "findOneByChannelAndCode(ChannelInterface $channel, string $code): ?ProductInterface",
            find_one_by_channel_and_code,
        )
        .method(
            "findOneByCode(string $code): ?ProductInterface",
            find_one_by_code,
        )
        .method(
            "findOneByIdHydrated(mixed $id): ?ProductInterface",
            find_one_by_id_hydrated,
        )
        .method("findByTaxon(TaxonInterface $taxon): array", find_by_taxon)
        .method(
            "findByProductTaxonIds(array $ids): array",
            find_by_product_taxon_ids,
        )
        .method(
            "findOneByChannelAndCodeWithAvailableAssociations(\
                 ChannelInterface $channel, string $code): ?ProductInterface",
            find_one_by_channel_and_code_with_available_associations,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let class = &args[1];
    this.call_of(
        r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductRepository",
        "__construct",
        &[entity_manager, class],
    )?;
    this.set(
        "associationHydrator",
        construct(
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            &[entity_manager, class],
        )?,
    )?;
    Ok(Value::Null)
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let taxon_id = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])?;
    if !taxon_id.is_null() {
        query_builder
            .call(
                "innerJoin",
                &[
                    &Value::from("o.productTaxons"),
                    &Value::from("productTaxon"),
                ],
            )?
            .call("andWhere", &[&Value::from("productTaxon.taxon = :taxonId")])?
            .call("setParameter", &[&Value::from("taxonId"), taxon_id])?;
    }
    Ok(query_builder)
}

/// `createShopListQueryBuilder()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn create_shop_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let taxon = &args[1];
    let locale = &args[2];
    let sorting = &args[3];
    let include_all_descendants = &args[4];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call("addSelect", &[&Value::from("productTaxon")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("o.productTaxons"),
                &Value::from("productTaxon"),
            ],
        )?;
    if include_all_descendants.is_truthy() {
        query_builder
            .call(
                "innerJoin",
                &[&Value::from("productTaxon.taxon"), &Value::from("taxon")],
            )?
            .call("andWhere", &[&Value::from("taxon.left >= :taxonLeft")])?
            .call("andWhere", &[&Value::from("taxon.right <= :taxonRight")])?
            .call("andWhere", &[&Value::from("taxon.root = :taxonRoot")])?
            .call(
                "setParameter",
                &[&Value::from("taxonLeft"), &taxon.call("getLeft", &[])?],
            )?
            .call(
                "setParameter",
                &[&Value::from("taxonRight"), &taxon.call("getRight", &[])?],
            )?
            .call(
                "setParameter",
                &[&Value::from("taxonRoot"), &taxon.call("getRoot", &[])?],
            )?;
    } else {
        query_builder
            .call("andWhere", &[&Value::from("productTaxon.taxon = :taxon")])?
            .call("setParameter", &[&Value::from("taxon"), taxon])?;
    }
    if !sorting.is_truthy() {
        query_builder
            .call(
                "leftJoin",
                &[
                    &Value::from("o.productTaxons"),
                    &Value::from("productTaxons"),
                    &Value::from("WITH"),
                    &Value::from("productTaxons.taxon = :taxonId"),
                ],
            )?
            .call(
                "orderBy",
                &[&Value::from("productTaxons.position"), &Value::from("ASC")],
            )?
            .call(
                "setParameter",
                &[&Value::from("taxonId"), &taxon.call("getId", &[])?],
            )?;
    }
    query_builder
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?;
    if sorting.has_item(&Value::from("price"))? {
        let sub_query = this
            .call("createQueryBuilder", &[&Value::from("m")])?
            .call("select", &[&Value::from("min(v.position)")])?
            .call(
                "innerJoin",
                &[&Value::from("m.variants"), &Value::from("v")],
            )?
            .call("andWhere", &[&Value::from("m.id = :product_id")])?
            .call("andWhere", &[&Value::from("v.enabled = :enabled")])?;
        query_builder
            .call("addSelect", &[&Value::from("variant")])?
            .call("addSelect", &[&Value::from("channelPricing")])?
            .call(
                "innerJoin",
                &[&Value::from("o.variants"), &Value::from("variant")],
            )?
            .call(
                "innerJoin",
                &[
                    &Value::from("variant.channelPricings"),
                    &Value::from("channelPricing"),
                ],
            )?
            .call(
                "andWhere",
                &[&Value::from("channelPricing.channelCode = :channelCode")],
            )?
            .call(
                "andWhere",
                &[&query_builder.call("expr", &[])?.call(
                    "in",
                    &[
                        &Value::from("variant.position"),
                        &php::str_replace(&[
                            &Value::from(":product_id"),
                            &Value::from("o.id"),
                            &sub_query.call("getDQL", &[])?,
                        ])?,
                    ],
                )?],
            )?
            .call(
                "setParameter",
                &[&Value::from("channelCode"), &channel.call("getCode", &[])?],
            )?
            .call(
                "setParameter",
                &[&Value::from("enabled"), &Value::from(true)],
            )?;
    }
    Ok(query_builder)
}

/// `findLatestByChannel()`.
fn find_latest_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let locale = &args[1];
    let count = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call(
            "addOrderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("setMaxResults", &[count])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByChannelAndSlug()`.
fn find_one_by_channel_and_slug(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let locale = &args[1];
    let slug = &args[2];
    let product = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from("translation.slug = :slug")])?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("slug"), slug])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &product,
            &Value::from(php_array![
                "images",
                "options",
                "options.translations",
                "variants",
                "variants.channelPricings",
                "variants.optionValues",
                "variants.optionValues.translations"
            ]),
        ],
    )?;
    Ok(product)
}

/// `findOneByChannelAndCode()`.
fn find_one_by_channel_and_code(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let code = &args[1];
    let product = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.code = :code")])?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("code"), code])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &product,
            &Value::from(php_array![
                "images",
                "options",
                "options.translations",
                "variants",
                "variants.channelPricings",
                "variants.optionValues",
                "variants.optionValues.translations"
            ]),
        ],
    )?;
    Ok(product)
}

/// `findOneByCode()`.
fn find_one_by_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.code = :code")])?
        .call("setParameter", &[&Value::from("code"), code])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByIdHydrated()`.
fn find_one_by_id_hydrated(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let product = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &product,
            &Value::from(php_array![
                "images",
                "options",
                "options.translations",
                "variants",
                "variants.channelPricings",
                "variants.optionValues",
                "variants.optionValues.translations",
                "attributes",
                "attributes.attribute",
                "attributes.attribute.translations"
            ]),
        ],
    )?;
    Ok(product)
}

/// `findByTaxon()`.
fn find_by_taxon(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    this.call("createQueryBuilder", &[&Value::from("product")])?
        .call("distinct", &[])?
        .call("addSelect", &[&Value::from("productTaxon")])?
        .call(
            "innerJoin",
            &[
                &Value::from("product.productTaxons"),
                &Value::from("productTaxon"),
            ],
        )?
        .call("andWhere", &[&Value::from("productTaxon.taxon = :taxon")])?
        .call("setParameter", &[&Value::from("taxon"), taxon])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByProductTaxonIds()`.
fn find_by_product_taxon_ids(this: &Value, args: &[Value]) -> Outcome {
    let ids = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.productTaxons"),
                &Value::from("productTaxon"),
                &Value::from("WITH"),
                &Value::from("productTaxon.id IN (:ids)"),
            ],
        )?
        .call("setParameter", &[&Value::from("ids"), ids])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByChannelAndCodeWithAvailableAssociations()`.
fn find_one_by_channel_and_code_with_available_associations(
    this: &Value,
    args: &[Value],
) -> Outcome {
    let channel = &args[0];
    let code = &args[1];
    let mut product = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("association")])?
        .call(
            "leftJoin",
            &[&Value::from("o.associations"), &Value::from("association")],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("association.associatedProducts"),
                &Value::from("associatedProduct"),
                &Value::from("WITH"),
                &Value::from("associatedProduct.enabled = :enabled"),
            ],
        )?
        .call("andWhere", &[&Value::from("o.code = :code")])?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("code"), code])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    if product.is_null() {
        product = this.call("findOneByChannelAndCode", &[channel, code])?;
        if product.is_null() {
            return Ok(Value::Null);
        }
        product.call("getAssociations", &[])?.call("clear", &[])?;
    }
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &product,
            &Value::from(php_array![
                "images",
                "options",
                "options.translations",
                "variants",
                "variants.channelPricings",
                "variants.optionValues",
                "variants.optionValues.translations"
            ]),
        ],
    )?;
    Ok(product)
}

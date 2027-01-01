//! `ProductVariantRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductVariantRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductVariantRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductVariantRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\CatalogPromotionInterface",
            r"Sylius\Component\Core\Model\TaxonInterface",
        ])
        .method(
            "createInventoryListQueryBuilder(string $locale): QueryBuilder",
            create_inventory_list_query_builder,
        )
        .method("findByTaxon(TaxonInterface $taxon): array", find_by_taxon)
        .method(
            "createCatalogPromotionListQueryBuilder(\
                 string $locale, CatalogPromotionInterface $catalogPromotion): QueryBuilder",
            create_catalog_promotion_list_query_builder,
        )
        .method(
            "countByProductOptionValueId(mixed $id): int",
            count_by_product_option_value_id,
        )
        .method("countTrackedOutOfStock(): int", count_tracked_out_of_stock)
        .register();
}

/// `createInventoryListQueryBuilder()`.
fn create_inventory_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "addSelect",
            &[
                &Value::from("translation"),
                &Value::from("product"),
                &Value::from("productTranslation"),
            ],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("product.translations"),
                &Value::from("productTranslation"),
                &Value::from("WITH"),
                &Value::from("productTranslation.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from("o.tracked = :tracked")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call(
            "setParameter",
            &[&Value::from("tracked"), &Value::from(true)],
        )
}

/// `findByTaxon()`.
fn find_by_taxon(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    this.call("createQueryBuilder", &[&Value::from("variant")])?
        .call(
            "innerJoin",
            &[&Value::from("variant.product"), &Value::from("product")],
        )?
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

/// `createCatalogPromotionListQueryBuilder()`.
fn create_catalog_promotion_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let catalog_promotion = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("o.channelPricings"),
                &Value::from("channelPricing"),
            ],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("channelPricing.appliedPromotions"),
                &Value::from("appliedPromotion"),
                &Value::from("WITH"),
                &Value::from("appliedPromotion = :catalogPromotion"),
            ],
        )?
        .call(
            "setParameter",
            &[&Value::from("catalogPromotion"), catalog_promotion],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])
}

/// `countByProductOptionValueId()`.
fn count_by_product_option_value_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call(
                "innerJoin",
                &[
                    &Value::from("o.optionValues"),
                    &Value::from("optionValue"),
                    &Value::from("WITH"),
                    &Value::from("optionValue.id = :id"),
                ],
            )?
            .call("setParameter", &[&Value::from("id"), id])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countTrackedOutOfStock()`.
fn count_tracked_out_of_stock(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call("andWhere", &[&Value::from("o.tracked = :tracked")])?
        .call("andWhere", &[&Value::from("o.onHand = :onHand")])?
        .call(
            "setParameter",
            &[&Value::from("tracked"), &Value::from(true)],
        )?
        .call("setParameter", &[&Value::from("onHand"), &Value::from(0)])?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}

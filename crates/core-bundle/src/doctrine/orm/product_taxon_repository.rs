//! `ProductTaxonRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductTaxonRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductTaxonRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ProductTaxonRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ProductTaxonInterface",
        ])
        .method(
            "createListQueryBuilderForTaxon(string $locale, int|string $taxonId): QueryBuilder",
            create_list_query_builder_for_taxon,
        )
        .method(
            "findOneByProductCodeAndTaxonCode(\
                 string $productCode, string $taxonCode): ?ProductTaxonInterface",
            find_one_by_product_code_and_taxon_code,
        )
        .register();
}

/// `createListQueryBuilderForTaxon()`.
fn create_list_query_builder_for_taxon(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let taxon_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("product.translations"),
                &Value::from("translations"),
                &Value::from("WITH"),
                &Value::from("translations.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from("o.taxon = :taxonId")])?
        .call("setParameter", &[&Value::from("taxonId"), taxon_id])?
        .call("setParameter", &[&Value::from("locale"), locale])
}

/// `findOneByProductCodeAndTaxonCode()`.
fn find_one_by_product_code_and_taxon_code(this: &Value, args: &[Value]) -> Outcome {
    let product_code = &args[0];
    let taxon_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("setParameter", &[&Value::from("productCode"), product_code])?
        .call(
            "innerJoin",
            &[&Value::from("o.taxon"), &Value::from("taxon")],
        )?
        .call("andWhere", &[&Value::from("taxon.code = :taxonCode")])?
        .call("setParameter", &[&Value::from("taxonCode"), taxon_code])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

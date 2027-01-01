//! `ProductVariantRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductVariantRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductVariantRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Product\Repository\ProductVariantRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
        ])
        .method(
            "createQueryBuilderByProductId(string $locale, mixed $productId): QueryBuilder",
            create_query_builder_by_product_id,
        )
        .method(
            "createQueryBuilderByProductCode(string $locale, string $productCode): QueryBuilder",
            create_query_builder_by_product_code,
        )
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method(
            "findByNameAndProduct(string $name, string $locale, ProductInterface $product): array",
            find_by_name_and_product,
        )
        .method(
            "findOneByCodeAndProductCode(\
                 string $code, string $productCode): ?ProductVariantInterface",
            find_one_by_code_and_product_code,
        )
        .method(
            "findByCodesAndProductCode(array $codes, string $productCode): array",
            find_by_codes_and_product_code,
        )
        .method("findByCodes(array $codes): array", find_by_codes)
        .method(
            "findOneByIdAndProductId(mixed $id, mixed $productId): ?ProductVariantInterface",
            find_one_by_id_and_product_id,
        )
        .method(
            "findByPhraseAndProductCode(\
                 string $phrase, string $locale, string $productCode): array",
            find_by_phrase_and_product_code,
        )
        .method(
            "findByPhrase(string $phrase, string $locale, ?int $limit = null): array",
            find_by_phrase,
        )
        .method("getCodesOfAllVariants(): array", get_codes_of_all_variants)
        .register();
}

/// `createQueryBuilderByProductId()`.
fn create_query_builder_by_product_id(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let product_id = &args[1];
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
        .call("andWhere", &[&Value::from("o.product = :productId")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("productId"), product_id])
}

/// `createQueryBuilderByProductCode()`.
fn create_query_builder_by_product_code(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let product_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("productCode"), product_code])
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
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

/// `findByNameAndProduct()`.
fn find_by_name_and_product(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    let product = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call("andWhere", &[&Value::from("translation.name = :name")])?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("andWhere", &[&Value::from("o.product = :product")])?
        .call("setParameter", &[&Value::from("name"), name])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("product"), product])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByCodeAndProductCode()`.
fn find_one_by_code_and_product_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let product_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("andWhere", &[&Value::from("o.code = :code")])?
        .call("setParameter", &[&Value::from("productCode"), product_code])?
        .call("setParameter", &[&Value::from("code"), code])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findByCodesAndProductCode()`.
fn find_by_codes_and_product_code(this: &Value, args: &[Value]) -> Outcome {
    let codes = &args[0];
    let product_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("andWhere", &[&Value::from("o.code IN (:codes)")])?
        .call("setParameter", &[&Value::from("productCode"), product_code])?
        .call("setParameter", &[&Value::from("codes"), codes])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByCodes()`.
fn find_by_codes(this: &Value, args: &[Value]) -> Outcome {
    let codes = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("product")])?
        .call("addSelect", &[&Value::from("channelPricings")])?
        .call("addSelect", &[&Value::from("appliedPromotions")])?
        .call("addSelect", &[&Value::from("productTaxon")])?
        .call("addSelect", &[&Value::from("taxon")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.channelPricings"),
                &Value::from("channelPricings"),
            ],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("channelPricings.appliedPromotions"),
                &Value::from("appliedPromotions"),
            ],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("product.productTaxons"),
                &Value::from("productTaxon"),
            ],
        )?
        .call(
            "leftJoin",
            &[&Value::from("productTaxon.taxon"), &Value::from("taxon")],
        )?
        .call("andWhere", &[&Value::from("o.code IN (:codes)")])?
        .call("setParameter", &[&Value::from("codes"), codes])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByIdAndProductId()`.
fn find_one_by_id_and_product_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let product_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.product = :productId")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("setParameter", &[&Value::from("productId"), product_id])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findByPhraseAndProductCode()`.
fn find_by_phrase_and_product_code(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let locale = &args[1];
    let product_code = &args[2];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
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
            &[&Value::from("o.product"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call(
            "andWhere",
            &[&expr.call(
                "orX",
                &[
                    &Value::from("translation.name LIKE :phrase"),
                    &Value::from("o.code LIKE :phrase"),
                ],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("phrase"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("productCode"), product_code])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByPhrase()`.
fn find_by_phrase(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let locale = &args[1];
    let limit = &args[2];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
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
            "andWhere",
            &[&expr.call(
                "orX",
                &[
                    &Value::from("translation.name LIKE :phrase"),
                    &Value::from("o.code LIKE :phrase"),
                ],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("phrase"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("orderBy", &[&Value::from("o.product"), &Value::from("ASC")])?
        .call(
            "addOrderBy",
            &[&Value::from("o.position"), &Value::from("ASC")],
        )?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `getCodesOfAllVariants()`.
fn get_codes_of_all_variants(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("o.code")])?
        .call("getQuery", &[])?
        .call("getArrayResult", &[])
}

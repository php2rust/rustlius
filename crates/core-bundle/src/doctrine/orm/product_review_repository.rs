//! `ProductReviewRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductReviewRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductReviewRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ProductReviewRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Review\Model\ReviewInterface",
        ])
        .method(
            "findLatestByProductId(mixed $productId, int $count): array",
            find_latest_by_product_id,
        )
        .method(
            "findAcceptedByProductSlugAndChannel(\
                 string $slug, string $locale, ChannelInterface $channel): array",
            find_accepted_by_product_slug_and_channel,
        )
        .method(
            "countAcceptedByProduct(ProductInterface $product): int",
            count_accepted_by_product,
        )
        .method(
            "createQueryBuilderByProductCode(string $locale, string $productCode): QueryBuilder",
            create_query_builder_by_product_code,
        )
        .method(
            "findOneByIdAndProductCode(mixed $id, string $productCode): ?ReviewInterface",
            find_one_by_id_and_product_code,
        )
        .method("countNew(): int", count_new)
        .register();
}

/// `findLatestByProductId()`.
fn find_latest_by_product_id(this: &Value, args: &[Value]) -> Outcome {
    let product_id = &args[0];
    let count = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.reviewSubject = :productId")])?
        .call("andWhere", &[&Value::from("o.status = :status")])?
        .call("setParameter", &[&Value::from("productId"), product_id])?
        .call(
            "setParameter",
            &[&Value::from("status"), &Value::from("accepted")],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[count])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findAcceptedByProductSlugAndChannel()`.
fn find_accepted_by_product_slug_and_channel(this: &Value, args: &[Value]) -> Outcome {
    let slug = &args[0];
    let locale = &args[1];
    let channel = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.reviewSubject"), &Value::from("product")],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("product.translations"),
                &Value::from("translation"),
            ],
        )?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("andWhere", &[&Value::from("translation.slug = :slug")])?
        .call(
            "andWhere",
            &[&Value::from(":channel MEMBER OF product.channels")],
        )?
        .call("andWhere", &[&Value::from("o.status = :status")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("slug"), slug])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "setParameter",
            &[&Value::from("status"), &Value::from("accepted")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `countAcceptedByProduct()`.
fn count_accepted_by_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call("andWhere", &[&Value::from("o.reviewSubject = :product")])?
        .call("andWhere", &[&Value::from("o.status = :status")])?
        .call("setParameter", &[&Value::from("product"), product])?
        .call(
            "setParameter",
            &[&Value::from("status"), &Value::from("accepted")],
        )?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}

/// `createQueryBuilderByProductCode()`.
fn create_query_builder_by_product_code(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let product_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.reviewSubject"), &Value::from("product")],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("product.translations"),
                &Value::from("translation"),
            ],
        )?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setParameter", &[&Value::from("productCode"), product_code])
}

/// `findOneByIdAndProductCode()`.
fn find_one_by_id_and_product_code(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let product_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.reviewSubject"), &Value::from("product")],
        )?
        .call("andWhere", &[&Value::from("product.code = :productCode")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("setParameter", &[&Value::from("productCode"), product_code])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `countNew()`.
fn count_new(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call("andWhere", &[&Value::from("o.status = :status")])?
        .call(
            "setParameter",
            &[&Value::from("status"), &Value::from("new")],
        )?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}

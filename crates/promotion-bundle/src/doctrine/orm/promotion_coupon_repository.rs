//! `PromotionCouponRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine/ORM/PromotionCouponRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Doctrine\ORM\PromotionCouponRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Promotion\Model\PromotionCouponInterface",
        ])
        .method(
            "createQueryBuilderByPromotionId(mixed $promotionId): QueryBuilder",
            create_query_builder_by_promotion_id,
        )
        .method(
            "countByCodeLength(\
                 int $codeLength, ?string $prefix = null, ?string $suffix = null): int",
            count_by_code_length,
        )
        .method(
            "findOneByCodeAndPromotionCode(\
                 string $code, string $promotionCode): ?PromotionCouponInterface",
            find_one_by_code_and_promotion_code,
        )
        .method(
            "createPaginatorForPromotion(string $promotionCode): iterable",
            create_paginator_for_promotion,
        )
        .register();
}

/// `createQueryBuilderByPromotionId()`.
fn create_query_builder_by_promotion_id(this: &Value, args: &[Value]) -> Outcome {
    let promotion_id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.promotion = :promotionId")])?
        .call("setParameter", &[&Value::from("promotionId"), promotion_id])
}

/// `countByCodeLength()`.
fn count_by_code_length(this: &Value, args: &[Value]) -> Outcome {
    let mut code_length = args[0].clone();
    let prefix = &args[1];
    let suffix = &args[2];
    if !prefix.is_null() {
        code_length = ops::add(&code_length, &php::strlen(&[prefix])?)?;
    }
    if !suffix.is_null() {
        code_length = ops::add(&code_length, &php::strlen(&[suffix])?)?;
    }
    let code_template = php::concat(&[prefix, &Value::from("%"), suffix])?;
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("LENGTH(o.code) = :codeLength")])?
            .call("andWhere", &[&Value::from("o.code LIKE :codeTemplate")])?
            .call("setParameter", &[&Value::from("codeLength"), &code_length])?
            .call(
                "setParameter",
                &[&Value::from("codeTemplate"), &code_template],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `findOneByCodeAndPromotionCode()`.
fn find_one_by_code_and_promotion_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let promotion_code = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "leftJoin",
            &[&Value::from("o.promotion"), &Value::from("promotion")],
        )?
        .call("where", &[&Value::from("promotion.code = :promotionCode")])?
        .call("andWhere", &[&Value::from("o.code = :code")])?
        .call(
            "setParameter",
            &[&Value::from("promotionCode"), promotion_code],
        )?
        .call("setParameter", &[&Value::from("code"), code])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `createPaginatorForPromotion()`.
fn create_paginator_for_promotion(this: &Value, args: &[Value]) -> Outcome {
    let promotion_code = &args[0];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "leftJoin",
            &[&Value::from("o.promotion"), &Value::from("promotion")],
        )?
        .call("where", &[&Value::from("promotion.code = :promotionCode")])?
        .call(
            "setParameter",
            &[&Value::from("promotionCode"), promotion_code],
        )?;
    this.call("getPaginator", &[&query_builder])
}

//! `OrderRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine/ORM/OrderRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Doctrine\ORM\OrderRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Order\Repository\OrderRepositoryInterface"])
        .import(&[
            "DateTimeInterface",
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .method("countPlacedOrders(): int", count_placed_orders)
        .method(
            "createCartQueryBuilder(): QueryBuilder",
            create_cart_query_builder,
        )
        .method("findLatest(int $count): array", find_latest)
        .method("findLatestCart(): ?OrderInterface", find_latest_cart)
        .method(
            "findOneByNumber(string $number): ?OrderInterface",
            find_one_by_number,
        )
        .method(
            "findOneByTokenValue(string $tokenValue): ?OrderInterface",
            find_one_by_token_value,
        )
        .method("findCartById(mixed $id): ?OrderInterface", find_cart_by_id)
        .method(
            "findCartsNotModifiedSince(\
                 DateTimeInterface $terminalDate, ?int $limit = null): array",
            find_carts_not_modified_since,
        )
        .method("findAllExceptCarts(): array", find_all_except_carts)
        .register();
}

/// `countPlacedOrders()`.
fn count_placed_orders(this: &Value, _: &[Value]) -> Outcome {
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.state != :state")])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("cart")],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `createCartQueryBuilder()`.
fn create_cart_query_builder(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("channel")])?
        .call("addSelect", &[&Value::from("customer")])?
        .call(
            "innerJoin",
            &[&Value::from("o.channel"), &Value::from("channel")],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )
}

/// `findLatest()`.
fn find_latest(this: &Value, args: &[Value]) -> Outcome {
    let count = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.checkoutCompletedAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[count])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findLatestCart()`.
fn find_latest_cart(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.checkoutCompletedAt"), &Value::from("DESC")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByNumber()`.
fn find_one_by_number(this: &Value, args: &[Value]) -> Outcome {
    let number = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call("andWhere", &[&Value::from("o.number = :number")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("number"), number])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByTokenValue()`.
fn find_one_by_token_value(this: &Value, args: &[Value]) -> Outcome {
    let token_value = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call("andWhere", &[&Value::from("o.tokenValue = :tokenValue")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findCartById()`.
fn find_cart_by_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findCartsNotModifiedSince()`.
fn find_carts_not_modified_since(this: &Value, args: &[Value]) -> Outcome {
    let terminal_date = &args[0];
    let limit = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.updatedAt < :terminalDate")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call(
            "setParameter",
            &[&Value::from("terminalDate"), terminal_date],
        )?;
    if !limit.is_null() {
        assert::positive_integer(&[limit])?;
        query_builder.call("setMaxResults", &[limit])?;
    }
    query_builder.call("getQuery", &[])?.call("getResult", &[])
}

/// `findAllExceptCarts()`.
fn find_all_except_carts(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

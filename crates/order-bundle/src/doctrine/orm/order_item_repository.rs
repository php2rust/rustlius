//! `OrderItemRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Doctrine/ORM/OrderItemRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Doctrine\ORM\OrderItemRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Order\Repository\OrderItemRepositoryInterface"])
        .import(&[r"Sylius\Component\Order\Model\OrderItemInterface"])
        .method(
            "findOneByIdAndCartId(mixed $id, mixed $cartId): ?OrderItemInterface",
            find_one_by_id_and_cart_id,
        )
        .method(
            "findOneByIdAndCartTokenValue(mixed $id, mixed $tokenValue): ?OrderItemInterface",
            find_one_by_id_and_cart_token_value,
        )
        .register();
}

/// `findOneByIdAndCartId()`.
fn find_one_by_id_and_cart_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let cart_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.order"), &Value::from("cart")],
        )?
        .call("andWhere", &[&Value::from("cart.state = :state")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("cart.id = :cartId")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("setParameter", &[&Value::from("cartId"), cart_id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByIdAndCartTokenValue()`.
fn find_one_by_id_and_cart_token_value(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let token_value = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.order"), &Value::from("cart")],
        )?
        .call("andWhere", &[&Value::from("cart.state = :state")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("cart.tokenValue = :tokenValue")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

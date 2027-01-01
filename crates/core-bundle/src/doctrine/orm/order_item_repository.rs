//! `OrderItemRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/OrderItemRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\OrderItemRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\OrderBundle\Doctrine\ORM\OrderItemRepository")
        .implements(&[r"Sylius\Component\Core\Repository\OrderItemRepositoryInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderItemInterface",
        ])
        .method(
            "findOneByIdAndCustomer(mixed $id, CustomerInterface $customer): ?OrderItemInterface",
            find_one_by_id_and_customer,
        )
        .method(
            "findOneByIdAndOrderTokenValue(int $id, string $tokenValue): ?OrderItemInterface",
            find_one_by_id_and_order_token_value,
        )
        .register();
}

/// `findOneByIdAndCustomer()`.
fn find_one_by_id_and_customer(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("innerJoin", &[&Value::from("o.order"), &Value::from("ord")])?
        .call(
            "innerJoin",
            &[&Value::from("ord.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("customer = :customer")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByIdAndOrderTokenValue()`.
fn find_one_by_id_and_order_token_value(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let token_value = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("innerJoin", &[&Value::from("o.order"), &Value::from("ord")])?;
    query_builder
        .call(
            "andWhere",
            &[&query_builder
                .call("expr", &[])?
                .call("eq", &[&Value::from("o.id"), &Value::from(":id")])?],
        )?
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "eq",
                &[&Value::from("ord.tokenValue"), &Value::from(":tokenValue")],
            )?],
        )?
        .call(
            "setParameter",
            &[&Value::from("id"), id, &Value::from("bigint")],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("tokenValue"),
                token_value,
                &Value::from("string"),
            ],
        )?;
    query_builder
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

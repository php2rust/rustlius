//! `PaymentRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/PaymentRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\PaymentRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\PaymentRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
        ])
        .method(
            "createListQueryBuilder(): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "findOneByOrderId(mixed $paymentId, mixed $orderId): ?PaymentInterface",
            find_one_by_order_id,
        )
        .method(
            "findOneByOrderToken(mixed $paymentId, string $orderToken): ?PaymentInterface",
            find_one_by_order_token,
        )
        .method(
            "findOneByCustomer(mixed $id, CustomerInterface $customer): ?PaymentInterface",
            find_one_by_customer,
        )
        .method(
            "findOneByCustomerAndOrderToken(\
                 mixed $id, CustomerInterface $customer, string $token): ?PaymentInterface",
            find_one_by_customer_and_order_token,
        )
        .method(
            "countNewByChannel(ChannelInterface $channel): int",
            count_new_by_channel,
        )
        .register();
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )
}

/// `findOneByOrderId()`.
fn find_one_by_order_id(this: &Value, args: &[Value]) -> Outcome {
    let payment_id = &args[0];
    let order_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :paymentId")])?
        .call("andWhere", &[&Value::from("o.order = :orderId")])?
        .call("setParameter", &[&Value::from("paymentId"), payment_id])?
        .call("setParameter", &[&Value::from("orderId"), order_id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByOrderToken()`.
fn find_one_by_order_token(this: &Value, args: &[Value]) -> Outcome {
    let payment_id = &args[0];
    let order_token = &args[1];
    this.call("createQueryBuilder", &[&Value::from("p")])?
        .call("innerJoin", &[&Value::from("p.order"), &Value::from("o")])?
        .call("andWhere", &[&Value::from("p.id = :paymentId")])?
        .call("andWhere", &[&Value::from("o.tokenValue = :orderToken")])?
        .call("setParameter", &[&Value::from("paymentId"), payment_id])?
        .call("setParameter", &[&Value::from("orderToken"), order_token])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByCustomer()`.
fn find_one_by_customer(this: &Value, args: &[Value]) -> Outcome {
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

/// `findOneByCustomerAndOrderToken()`.
fn find_one_by_customer_and_order_token(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let customer = &args[1];
    let token = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("innerJoin", &[&Value::from("o.order"), &Value::from("ord")])?
        .call(
            "innerJoin",
            &[&Value::from("ord.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("customer = :customer")])?
        .call("andWhere", &[&Value::from("ord.tokenValue = :token")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("setParameter", &[&Value::from("token"), token])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `countNewByChannel()`.
fn count_new_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call(
            "innerJoin",
            &[&Value::from("o.order"), &Value::from("orders")],
        )?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("orders.channel = :channel")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("new")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}

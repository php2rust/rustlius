//! `ShipmentRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ShipmentRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ShipmentRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\ShipmentInterface",
        ])
        .method(
            "createListQueryBuilder(): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "findOneByOrderId(mixed $shipmentId, mixed $orderId): ?ShipmentInterface",
            find_one_by_order_id,
        )
        .method(
            "findOneByOrderTokenAndChannel(\
                 mixed $shipmentId, string $tokenValue, ChannelInterface $channel): \
                 ?ShipmentInterface",
            find_one_by_order_token_and_channel,
        )
        .method(
            "findOneByCustomer(mixed $id, CustomerInterface $customer): ?ShipmentInterface",
            find_one_by_customer,
        )
        .method(
            "findOneByCustomerAndOrderToken(\
                 mixed $id, CustomerInterface $customer, string $token): ?ShipmentInterface",
            find_one_by_customer_and_order_token,
        )
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method(
            "countReadyByChannel(ChannelInterface $channel): int",
            count_ready_by_channel,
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
    let shipment_id = &args[0];
    let order_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :shipmentId")])?
        .call("andWhere", &[&Value::from("o.order = :orderId")])?
        .call("setParameter", &[&Value::from("shipmentId"), shipment_id])?
        .call("setParameter", &[&Value::from("orderId"), order_id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneByOrderTokenAndChannel()`.
fn find_one_by_order_token_and_channel(this: &Value, args: &[Value]) -> Outcome {
    let shipment_id = &args[0];
    let token_value = &args[1];
    let channel = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.order"), &Value::from("orders")],
        )?
        .call("andWhere", &[&Value::from("o.id = :shipmentId")])?
        .call(
            "andWhere",
            &[&Value::from("orders.tokenValue = :tokenValue")],
        )?
        .call("andWhere", &[&Value::from("orders.channel = :channel")])?
        .call("setParameter", &[&Value::from("shipmentId"), shipment_id])?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("setParameter", &[&Value::from("channel"), channel])?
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
        .call("setParameter", &[&Value::from("localeCode"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `countReadyByChannel()`.
fn count_ready_by_channel(this: &Value, args: &[Value]) -> Outcome {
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
            &[&Value::from("state"), &Value::from("ready")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}

//! `OrderItemUnitRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/OrderItemUnitRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\OrderItemUnitRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\OrderItemUnitRepositoryInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
        ])
        .method(
            "findOneByCustomer(mixed $id, CustomerInterface $customer): ?OrderItemUnitInterface",
            find_one_by_customer,
        )
        .method(
            "preloadAdjustments(array $orderItemUnits): void",
            preload_adjustments,
        )
        .register();
}

/// `findOneByCustomer()`.
fn find_one_by_customer(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.orderItem"), &Value::from("orderItem")],
        )?
        .call(
            "innerJoin",
            &[&Value::from("orderItem.order"), &Value::from("ord")],
        )?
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

/// `preloadAdjustments()`.
fn preload_adjustments(this: &Value, args: &[Value]) -> Outcome {
    let order_item_units = &args[0];
    if same(&Value::from(PhpArray::new()), order_item_units) {
        return Ok(Value::Null);
    }
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("adjustment")])?
        .call(
            "leftJoin",
            &[&Value::from("o.adjustments"), &Value::from("adjustment")],
        )?
        .call("andWhere", &[&Value::from("o IN (:orderItemUnits)")])?
        .call(
            "setParameter",
            &[&Value::from("orderItemUnits"), order_item_units],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    Ok(Value::Null)
}

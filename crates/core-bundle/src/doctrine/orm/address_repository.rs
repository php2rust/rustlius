//! `AddressRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/AddressRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\AddressRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\AddressingBundle\Doctrine\ORM\AddressRepository")
        .implements(&[r"Sylius\Component\Core\Repository\AddressRepositoryInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
        ])
        .method(
            "findByCustomer(CustomerInterface $customer): array",
            find_by_customer,
        )
        .method(
            "findOneByCustomer(string $id, CustomerInterface $customer): ?AddressInterface",
            find_one_by_customer,
        )
        .register();
}

/// `findByCustomer()`.
fn find_by_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("customer = :customer")])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByCustomer()`.
fn find_one_by_customer(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("customer = :customer")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

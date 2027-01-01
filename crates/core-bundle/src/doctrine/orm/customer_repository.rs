//! `CustomerRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/CustomerRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\CustomerRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\CustomerRepositoryInterface"])
        .import(&["DateTimeInterface"])
        .method("countCustomers(): int", count_customers)
        .method(
            "countCustomersInPeriod(\
                 DateTimeInterface $startDate, DateTimeInterface $endDate): int",
            count_customers_in_period,
        )
        .method("findLatest(int $count): array", find_latest)
        .register();
}

/// `countCustomers()`.
fn count_customers(this: &Value, _: &[Value]) -> Outcome {
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countCustomersInPeriod()`.
fn count_customers_in_period(this: &Value, args: &[Value]) -> Outcome {
    let start_date = &args[0];
    let end_date = &args[1];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("where", &[&Value::from("o.createdAt >= :startDate")])?
            .call("andWhere", &[&Value::from("o.createdAt <= :endDate")])?
            .call("setParameter", &[&Value::from("startDate"), start_date])?
            .call("setParameter", &[&Value::from("endDate"), end_date])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `findLatest()`.
fn find_latest(this: &Value, args: &[Value]) -> Outcome {
    let count = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "addOrderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[count])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

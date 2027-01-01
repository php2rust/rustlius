//! `CustomerGroupRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Doctrine/ORM/CustomerGroupRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CustomerBundle\Doctrine\ORM\CustomerGroupRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Customer\Repository\CustomerGroupRepositoryInterface"])
        .method(
            "findByPhrase(string $phrase, ?int $limit = null): iterable",
            find_by_phrase,
        )
        .register();
}

/// `findByPhrase()`.
fn find_by_phrase(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let limit = &args[1];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&expr.call(
                "orX",
                &[
                    &Value::from("o.code LIKE :phrase"),
                    &Value::from("o.name LIKE :phrase"),
                ],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("phrase"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("addOrderBy", &[&Value::from("o.name"), &Value::from("ASC")])?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

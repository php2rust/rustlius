//! `ShippingMethodRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Doctrine/ORM/ShippingMethodRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Doctrine\ORM\ShippingMethodRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Shipping\Repository\ShippingMethodRepositoryInterface"])
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method("findEnabledWithRules(): array", find_enabled_with_rules)
        .register();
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
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findEnabledWithRules()`.
fn find_enabled_with_rules(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("rules")])?
        .call(
            "leftJoin",
            &[&Value::from("o.rules"), &Value::from("rules")],
        )?
        .call("andWhere", &[&Value::from("o.enabled = :enabled")])?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

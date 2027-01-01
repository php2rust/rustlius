//! `ShippingCountryRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/ShippingCountryRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\ShippingCountryRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $countryRepository")
        .method(
            "__construct(RepositoryInterface $countryRepository)",
            constructor,
        )
        .method(
            "isEligible(PromotionSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\UnsupportedTypeException",
            &[
                subject,
                &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
            ],
        )?);
    }
    let address = subject.call("getShippingAddress", &[])?;
    if address.is_null() {
        return Ok(Value::from(false));
    }
    let country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => address.call("getCountryCode", &[])?],
        )],
    )?;
    if !country.is_a(r"Sylius\Component\Addressing\Model\CountryInterface") {
        return Ok(Value::from(false));
    }
    Ok(Value::from(same(
        &country.call("getCode", &[])?,
        &configuration.item(&Value::from("country"))?,
    )))
}

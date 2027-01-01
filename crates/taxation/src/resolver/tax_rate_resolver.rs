//! `TaxRateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Resolver/TaxRateResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxation\Resolver\TaxRateResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxation\Resolver\TaxRateResolverInterface"])
        .import(&[
            r"Sylius\Component\Taxation\Checker\TaxRateDateEligibilityCheckerInterface",
            r"Sylius\Component\Taxation\Model\TaxRateInterface",
            r"Sylius\Component\Taxation\Model\TaxableInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("protected RepositoryInterface $taxRateRepository")
        .property("protected TaxRateDateEligibilityCheckerInterface $taxRateDateChecker")
        .method(
            "__construct(\
                 RepositoryInterface $taxRateRepository, TaxRateDateEligibilityCheckerInterface \
                 $taxRateDateChecker)",
            constructor,
        )
        .method(
            "resolve(TaxableInterface $taxable, array $criteria = []): ?TaxRateInterface",
            resolve,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxRateRepository", args[0].clone())?;
    this.set("taxRateDateChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let taxable = &args[0];
    let mut criteria = args[1].clone();
    let category = taxable.call("getTaxCategory", &[])?;
    if category.is_null() {
        return Ok(Value::Null);
    }
    criteria = php::array_merge(&[
        &Value::from(php_array!["category" => category.clone()]),
        &criteria,
    ])?;
    let tax_rates = this
        .get("taxRateRepository")?
        .call("findBy", &[&criteria])?;
    for (_, tax_rate) in tax_rates.pairs()? {
        if this
            .get("taxRateDateChecker")?
            .call("isEligible", &[&tax_rate])?
            .is_truthy()
        {
            return Ok(tax_rate);
        }
    }
    Ok(Value::Null)
}

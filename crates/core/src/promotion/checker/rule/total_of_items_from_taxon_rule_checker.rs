//! `TotalOfItemsFromTaxonRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/TotalOfItemsFromTaxonRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Promotion\Checker\Rule\TotalOfItemsFromTaxonRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
        ])
        .property("private TaxonRepositoryInterface $taxonRepository")
        .method(
            "__construct(TaxonRepositoryInterface $taxonRepository)",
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
    this.set("taxonRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let mut configuration = args[1].clone();
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\UnsupportedTypeException",
            &[
                subject,
                &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
            ],
        )?);
    }
    let channel_code = subject.call("getChannel", &[])?.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)? {
        return Ok(Value::from(false));
    }
    configuration = configuration.item(&channel_code)?;
    if !configuration.has_item(&Value::from("taxon"))?
        || !configuration.has_item(&Value::from("amount"))?
    {
        return Ok(Value::from(false));
    }
    let target_taxon = this.get("taxonRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => configuration.item(&Value::from("taxon"))?],
        )],
    )?;
    if !target_taxon.is_a(r"Sylius\Component\Core\Model\TaxonInterface") {
        return Ok(Value::from(false));
    }
    let mut items_with_taxon_total = Value::from(0);
    for (_, item) in subject.call("getItems", &[])?.pairs()? {
        if item
            .call("getProduct", &[])?
            .call("hasTaxon", &[&target_taxon])?
            .is_truthy()
        {
            items_with_taxon_total =
                ops::add(&items_with_taxon_total, &item.call("getTotal", &[])?)?;
        }
    }
    Ok(Value::from(!ops::less(
        &items_with_taxon_total,
        &configuration.item(&Value::from("amount"))?,
    )))
}

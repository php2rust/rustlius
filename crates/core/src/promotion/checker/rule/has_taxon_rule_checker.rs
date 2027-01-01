//! `HasTaxonRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Rule/HasTaxonRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Rule\HasTaxonRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Checker\Rule\RuleCheckerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .method(
            "isEligible(PromotionSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .method(
            "private hasProductValidTaxon(ProductInterface $product, array $configuration): bool",
            has_product_valid_taxon,
        )
        .register();
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    if !configuration.has_item(&Value::from("taxons"))? {
        return Ok(Value::from(false));
    }
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\UnsupportedTypeException",
            &[
                subject,
                &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
            ],
        )?);
    }
    for (_, item) in subject.call("getItems", &[])?.pairs()? {
        if this
            .call(
                "hasProductValidTaxon",
                &[&item.call("getProduct", &[])?, configuration],
            )?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `hasProductValidTaxon()`.
fn has_product_valid_taxon(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let configuration = &args[1];
    for (_, taxon) in product.call("getTaxons", &[])?.pairs()? {
        if php::in_array(&[
            &taxon.call("getCode", &[])?,
            &configuration.item(&Value::from("taxons"))?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

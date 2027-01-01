//! `TaxonInPromotionRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/TaxonInPromotionRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\TaxonInPromotionRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Checker\TaxonInPromotionRuleCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $promotionRuleRepository")
        .method(
            "__construct(RepositoryInterface $promotionRuleRepository)",
            constructor,
        )
        .method("isInUse(TaxonInterface $taxon): bool", is_in_use)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionRuleRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isInUse()`.
fn is_in_use(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    let promotion_rules = this.get("promotionRuleRepository")?.call(
        "findBy",
        &[&Value::from(
            php_array!["type" => "total_of_items_from_taxon"],
        )],
    )?;
    for (_, promotion_rule) in promotion_rules.pairs()? {
        let configuration = promotion_rule.call("getConfiguration", &[])?;
        for (_, value) in configuration.pairs()? {
            if value.has_item(&Value::from("taxon"))?
                && same(
                    &taxon.call("getCode", &[])?,
                    &value.item(&Value::from("taxon"))?,
                )
            {
                return Ok(Value::from(true));
            }
        }
    }
    Ok(Value::from(false))
}

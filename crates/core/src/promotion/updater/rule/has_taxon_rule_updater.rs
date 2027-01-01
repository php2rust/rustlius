//! `HasTaxonRuleUpdater`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Updater/Rule/HasTaxonRuleUpdater.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Updater\Rule\HasTaxonRuleUpdater";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Updater\Rule\TaxonAwareRuleUpdaterInterface",
        ])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $promotionRuleRepository")
        .property("private EntityManagerInterface $manager")
        .method(
            "__construct(\
                 RepositoryInterface $promotionRuleRepository, EntityManagerInterface \
                 $manager)",
            constructor,
        )
        .method(
            "updateAfterDeletingTaxon(TaxonInterface $taxon): array",
            update_after_deleting_taxon,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionRuleRepository", args[0].clone())?;
    this.set("manager", args[1].clone())?;
    Ok(Value::Null)
}

/// `updateAfterDeletingTaxon()`.
fn update_after_deleting_taxon(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    let mut updated_promotion_codes = Value::from(PhpArray::new());
    let promotion_rules = this
        .get("promotionRuleRepository")?
        .call("findBy", &[&Value::from(php_array!["type" => "has_taxon"])])?;
    for (_, promotion_rule) in promotion_rules.pairs()? {
        let mut configuration = promotion_rule.call("getConfiguration", &[])?;
        if php::in_array(&[
            &taxon.call("getCode", &[])?,
            &configuration.item(&Value::from("taxons"))?,
        ])?
        .is_truthy()
        {
            {
                let value = php::array_values(&[&php::array_diff(&[
                    &configuration.item(&Value::from("taxons"))?,
                    &Value::from(php_array![taxon.call("getCode", &[])?]),
                ])?])?;
                php::assign(&mut configuration, &[Some("taxons".into())], value)?;
            }
            promotion_rule.call("setConfiguration", &[&configuration])?;
            php::assign(
                &mut updated_promotion_codes,
                &[None],
                promotion_rule
                    .call("getPromotion", &[])?
                    .call("getCode", &[])?,
            )?;
        }
    }
    this.get("manager")?.call("flush", &[])?;
    Ok(updated_promotion_codes)
}

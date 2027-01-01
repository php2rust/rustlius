//! `CatalogPromotionStateProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/CatalogPromotionStateProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionStateProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionStateProcessorInterface"])
.import(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\CatalogPromotionEligibilityCheckerInterface", r"Sylius\Component\Core\Model\CatalogPromotionInterface"])
.property("private CatalogPromotionEligibilityCheckerInterface $catalogPromotionEligibilityChecker")
.property("private StateMachineInterface $stateMachine")
.method("__construct(\
                 CatalogPromotionEligibilityCheckerInterface \
                 $catalogPromotionEligibilityChecker, StateMachineInterface $stateMachine)", constructor)
.method("process(CatalogPromotionInterface $catalogPromotion): void", process)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionEligibilityChecker", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    if this
        .get("stateMachine")?
        .call(
            "can",
            &[
                catalog_promotion,
                &Value::from("sylius_catalog_promotion"),
                &Value::from("process"),
            ],
        )?
        .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                catalog_promotion,
                &Value::from("sylius_catalog_promotion"),
                &Value::from("process"),
            ],
        )?;
        return Ok(Value::Null);
    }
    if !this
        .get("catalogPromotionEligibilityChecker")?
        .call("isCatalogPromotionEligible", &[catalog_promotion])?
        .is_truthy()
    {
        if this
            .get("stateMachine")?
            .call(
                "can",
                &[
                    catalog_promotion,
                    &Value::from("sylius_catalog_promotion"),
                    &Value::from("deactivate"),
                ],
            )?
            .is_truthy()
        {
            this.get("stateMachine")?.call(
                "apply",
                &[
                    catalog_promotion,
                    &Value::from("sylius_catalog_promotion"),
                    &Value::from("deactivate"),
                ],
            )?;
        }
        return Ok(Value::Null);
    }
    if this
        .get("stateMachine")?
        .call(
            "can",
            &[
                catalog_promotion,
                &Value::from("sylius_catalog_promotion"),
                &Value::from("activate"),
            ],
        )?
        .is_truthy()
    {
        this.get("stateMachine")?.call(
            "apply",
            &[
                catalog_promotion,
                &Value::from("sylius_catalog_promotion"),
                &Value::from("activate"),
            ],
        )?;
    }
    Ok(Value::Null)
}

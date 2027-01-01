//! `OrderPromotionsIntegrityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Order/Checker/OrderPromotionsIntegrityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Order\Checker\OrderPromotionsIntegrityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\Order\Checker\OrderPromotionsIntegrityCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PromotionInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
        ])
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method("check(OrderInterface $order): ?PromotionInterface", check)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderProcessor", args[0].clone())?;
    Ok(Value::Null)
}

/// `check()`.
fn check(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let previous_promotions =
        collection::from(&order.call("getPromotions", &[])?.call("toArray", &[])?)?;
    this.get("orderProcessor")?.call("process", &[order])?;
    for (_, previous_promotion) in previous_promotions.pairs()? {
        if !order
            .call("getPromotions", &[])?
            .call("contains", &[&previous_promotion])?
            .is_truthy()
        {
            return Ok(previous_promotion);
        }
    }
    Ok(Value::Null)
}

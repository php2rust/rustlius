//! `ProductDeletionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ProductDeletionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ProductDeletionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Promotion\Checker\ProductInPromotionRuleCheckerInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        ])
        .property("private ProductInPromotionRuleCheckerInterface $productInPromotionRuleChecker")
        .method(
            "__construct(ProductInPromotionRuleCheckerInterface $productInPromotionRuleChecker)",
            constructor,
        )
        .method(
            "protectFromRemovingProductInUseByPromotionRule(GenericEvent $event): void",
            protect_from_removing_product_in_use_by_promotion_rule,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productInPromotionRuleChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `protectFromRemovingProductInUseByPromotionRule()`.
fn protect_from_removing_product_in_use_by_promotion_rule(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    if this
        .get("productInPromotionRuleChecker")?
        .call("isInUse", &[&product])?
        .is_truthy()
    {
        event.call("setMessageType", &[&Value::from("error")])?;
        event.call(
            "setMessage",
            &[&Value::from("sylius.product.in_use_by_promotion_rule")],
        )?;
        event.call("stopPropagation", &[])?;
    }
    Ok(Value::Null)
}

//! `ProductDeletionEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/ProductDeletionEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\ProductDeletionEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Core\Promotion\Checker\ProductInPromotionRuleCheckerInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private ProductInPromotionRuleCheckerInterface $productInPromotionRuleChecker")
        .method(
            "__construct(ProductInPromotionRuleCheckerInterface $productInPromotionRuleChecker)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "protectFromRemovingProductInUseByPromotionRule(ViewEvent $event): void",
            protect_from_removing_product_in_use_by_promotion_rule,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productInPromotionRuleChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array!["protectFromRemovingProductInUseByPromotionRule", 33])],
    ))
}

/// `protectFromRemovingProductInUseByPromotionRule()`.
fn protect_from_removing_product_in_use_by_promotion_rule(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getControllerResult", &[])?;
    if !product.is_a(r"Sylius\Component\Core\Model\ProductInterface")
        || !same(
            &event.call("getRequest", &[])?.call("getMethod", &[])?,
            &Value::from("DELETE"),
        )
    {
        return Ok(Value::Null);
    }
    if this
        .get("productInPromotionRuleChecker")?
        .call("isInUse", &[&product])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Core\Exception\ResourceDeleteException",
            &[
                &Value::Null,
                &Value::from("Cannot delete a product that is in use by a promotion rule."),
            ],
        )?);
    }
    Ok(Value::Null)
}

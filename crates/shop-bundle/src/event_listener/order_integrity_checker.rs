//! `OrderIntegrityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/OrderIntegrityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\OrderIntegrityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\EventListener\OrderIntegrityCheckerInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\CoreBundle\Order\Checker\OrderPromotionsIntegrityCheckerInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private RouterInterface $router")
        .property("private ObjectManager $manager")
        .property(
            "private OrderPromotionsIntegrityCheckerInterface $orderPromotionsIntegrityChecker",
        )
        .method(
            "__construct(\
                 RouterInterface $router, ObjectManager $manager, \
                 OrderPromotionsIntegrityCheckerInterface $orderPromotionsIntegrityChecker)",
            constructor,
        )
        .method("check(GenericEvent $event): void", check)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("manager", args[1].clone())?;
    this.set("orderPromotionsIntegrityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `check()`.
fn check(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    let old_total = order.call("getTotal", &[])?;
    let promotion = this
        .get("orderPromotionsIntegrityChecker")?
        .call("check", &[&order])?;
    if promotion.is_truthy() {
        event.call(
            "stop",
            &[
                &Value::from("sylius.order.promotion_integrity"),
                &Value::from("error"),
                &Value::from(php_array!["%promotionName%" => promotion.call("getName", &[])?]),
            ],
        )?;
        event.call(
            "setResponse",
            &[&construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&this
                    .get("router")?
                    .call("generate", &[&Value::from("sylius_shop_checkout_complete")])?],
            )?],
        )?;
        this.get("manager")?.call("persist", &[&order])?;
        this.get("manager")?.call("flush", &[])?;
        return Ok(Value::Null);
    }
    if !same(&order.call("getTotal", &[])?, &old_total) {
        event.call(
            "stop",
            &[
                &Value::from("sylius.order.total_integrity"),
                &Value::from("error"),
            ],
        )?;
        event.call(
            "setResponse",
            &[&construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&this
                    .get("router")?
                    .call("generate", &[&Value::from("sylius_shop_checkout_complete")])?],
            )?],
        )?;
        this.get("manager")?.call("persist", &[&order])?;
        this.get("manager")?.call("flush", &[])?;
    }
    Ok(Value::Null)
}

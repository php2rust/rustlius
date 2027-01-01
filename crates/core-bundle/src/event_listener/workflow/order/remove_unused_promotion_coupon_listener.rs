//! `RemoveUnusedPromotionCouponListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order/RemoveUnusedPromotionCouponListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\Workflow\Order\RemoveUnusedPromotionCouponListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Promotion\Remover\UnusedPromotionCouponRemoverInterface",
            r"Symfony\Component\Workflow\Event\TransitionEvent",
        ])
        .property("private UnusedPromotionCouponRemoverInterface $unusedPromotionCouponRemover")
        .method(
            "__construct(UnusedPromotionCouponRemoverInterface $unusedPromotionCouponRemover)",
            constructor,
        )
        .method("__invoke(TransitionEvent $event): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("unusedPromotionCouponRemover", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("unusedPromotionCouponRemover")?
        .call("remove", &[&order])?;
    Ok(Value::Null)
}

//! `PaymentPreCompleteListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/PaymentPreCompleteListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\PaymentPreCompleteListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Component\Core\Inventory\Checker\OrderItemAvailabilityCheckerInterface", r"Sylius\Component\Core\Model\ProductVariantInterface", r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface", r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent"])
.property("private AvailabilityCheckerInterface|OrderItemAvailabilityCheckerInterface $availabilityChecker")
.method("__construct(\
                 AvailabilityCheckerInterface|OrderItemAvailabilityCheckerInterface \
                 $availabilityChecker)", constructor)
.method("checkStockAvailability(GenericEvent $event): void", check_stock_availability)
.method("private isStockSufficient(ProductVariantInterface $variant, int $quantity): bool", is_stock_sufficient)
.method("private stopEvent(GenericEvent $event, string $variantCode): void", stop_event)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("availabilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `checkStockAvailability()`.
fn check_stock_availability(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let payment = event.call("getSubject", &[])?;
    let order_items = payment.call("getOrder", &[])?.call("getItems", &[])?;
    for (_, order_item) in order_items.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if this
            .get("availabilityChecker")?
            .is_a(r"Sylius\Component\Core\Inventory\Checker\OrderItemAvailabilityCheckerInterface")
        {
            if !this
                .get("availabilityChecker")?
                .call("isReservedStockSufficient", &[&order_item])?
                .is_truthy()
            {
                this.call("stopEvent", &[event, &variant.call("getCode", &[])?])?;
                break;
            }
            continue;
        }
        if !this
            .call(
                "isStockSufficient",
                &[&variant, &order_item.call("getQuantity", &[])?],
            )?
            .is_truthy()
        {
            this.call("stopEvent", &[event, &variant.call("getCode", &[])?])?;
            break;
        }
    }
    Ok(Value::Null)
}

/// `isStockSufficient()`.
fn is_stock_sufficient(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let quantity = &args[1];
    if !variant.call("isTracked", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    Ok(Value::from(
        !ops::less(
            &ops::sub(&variant.call("getOnHold", &[])?, quantity)?,
            &Value::from(0),
        ) && !ops::less(
            &ops::sub(&variant.call("getOnHand", &[])?, quantity)?,
            &Value::from(0),
        ),
    ))
}

/// `stopEvent()`.
fn stop_event(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let variant_code = &args[1];
    event.call("setMessageType", &[&Value::from("error")])?;
    event.call(
        "setMessage",
        &[&Value::from("sylius.resource.payment.cannot_be_completed")],
    )?;
    event.call(
        "setMessageParameters",
        &[&Value::from(
            php_array!["%productVariantCode%" => variant_code.clone()],
        )],
    )?;
    event.call("stopPropagation", &[])?;
    Ok(Value::Null)
}

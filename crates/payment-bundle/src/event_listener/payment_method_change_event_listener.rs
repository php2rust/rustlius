//! `PaymentMethodChangeEventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/EventListener/PaymentMethodChangeEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\EventListener\PaymentMethodChangeEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\Event\PostUpdateEventArgs",
            r"Sylius\Component\Payment\Canceller\PaymentRequestCancellerInterface",
        ])
        .property("private PaymentRequestCancellerInterface $paymentRequestCanceller")
        .method(
            "__construct(PaymentRequestCancellerInterface $paymentRequestCanceller)",
            constructor,
        )
        .method("postUpdate(PostUpdateEventArgs $args): void", post_update)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestCanceller", args[0].clone())?;
    Ok(Value::Null)
}

/// `postUpdate()`.
fn post_update(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    let entity = args_.call("getObject", &[])?;
    if !entity.is_a(r"Sylius\Component\Payment\Model\PaymentInterface") {
        return Ok(Value::Null);
    }
    let change_set = args_
        .call("getObjectManager", &[])?
        .call("getUnitOfWork", &[])?
        .call("getEntityChangeSet", &[&entity])?;
    if php::array_key_exists(&[&Value::from("method"), &change_set])?.is_truthy() {
        let list = change_set.item(&Value::from("method"))?;
        let old_method = list.item(&Value::from(0))?;
        let new_method = list.item(&Value::from(1))?;
        if new_method.is_null() {
            return Ok(Value::Null);
        }
        if !same(&old_method, &new_method) {
            this.get("paymentRequestCanceller")?.call(
                "cancelPaymentRequests",
                &[
                    &entity.call("getId", &[])?,
                    &new_method.call("getCode", &[])?,
                ],
            )?;
        }
    }
    Ok(Value::Null)
}

//! `ChangePaymentMethodHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/ChangePaymentMethodHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\ChangePaymentMethodHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Changer\PaymentMethodChangerInterface",
            r"Sylius\Bundle\ApiBundle\Command\Account\ChangePaymentMethod",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private PaymentMethodChangerInterface $paymentMethodChanger")
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 PaymentMethodChangerInterface $paymentMethodChanger, OrderRepositoryInterface \
                 $orderRepository)",
            constructor,
        )
        .method(
            "__invoke(ChangePaymentMethod $changePaymentMethod): OrderInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodChanger", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let change_payment_method = &args[0];
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => change_payment_method.get("orderTokenValue")?],
        )],
    )?;
    assert::not_null(&[&order, &Value::from("Order has not been found.")])?;
    this.get("paymentMethodChanger")?.call(
        "changePaymentMethod",
        &[
            &change_payment_method.get("paymentMethodCode")?,
            &change_payment_method.get("paymentId")?,
            &order,
        ],
    )
}

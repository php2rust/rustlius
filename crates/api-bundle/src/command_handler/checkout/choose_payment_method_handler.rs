//! `ChoosePaymentMethodHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/ChoosePaymentMethodHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\ChoosePaymentMethodHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\ApiBundle\Changer\PaymentMethodChangerInterface",
            r"Sylius\Bundle\ApiBundle\Command\Checkout\ChoosePaymentMethod",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Core\Repository\PaymentRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private PaymentRepositoryInterface $paymentRepository")
        .property("private StateMachineInterface $stateMachine")
        .property("private PaymentMethodChangerInterface $paymentMethodChanger")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, PaymentMethodRepositoryInterface \
                 $paymentMethodRepository, PaymentRepositoryInterface $paymentRepository, \
                 StateMachineInterface $stateMachine, PaymentMethodChangerInterface \
                 $paymentMethodChanger)",
            constructor,
        )
        .method(
            "__invoke(ChoosePaymentMethod $choosePaymentMethod): OrderInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("paymentMethodRepository", args[1].clone())?;
    this.set("paymentRepository", args[2].clone())?;
    this.set("stateMachine", args[3].clone())?;
    this.set("paymentMethodChanger", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let choose_payment_method = &args[0];
    let cart = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => choose_payment_method.get("orderTokenValue")?],
        )],
    )?;
    assert::not_null(&[&cart, &Value::from("Cart has not been found.")])?;
    let payment_method_code = choose_payment_method.get("paymentMethodCode")?;
    let payment_id = choose_payment_method.get("paymentId")?;
    if same(&cart.call("getState", &[])?, &Value::from("new")) {
        this.get("paymentMethodChanger")?.call(
            "changePaymentMethod",
            &[&payment_method_code, &payment_id, &cart],
        )?;
        return Ok(cart);
    }
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => payment_method_code.clone()],
        )],
    )?;
    assert::not_null(&[
        &payment_method,
        &Value::from("Payment method has not been found"),
    ])?;
    let payment = this.get("paymentRepository")?.call(
        "findOneByOrderId",
        &[&payment_id, &cart.call("getId", &[])?],
    )?;
    assert::not_null(&[
        &payment,
        &Value::from("Can not find payment with given identifier."),
    ])?;
    if same(&cart.call("getState", &[])?, &Value::from("cart")) {
        assert::is_true(&[
            &this.get("stateMachine")?.call(
                "can",
                &[
                    &cart,
                    &Value::from("sylius_order_checkout"),
                    &Value::from("select_payment"),
                ],
            )?,
            &Value::from("Order cannot have payment method assigned."),
        ])?;
        payment.call("setMethod", &[&payment_method])?;
        this.get("stateMachine")?.call(
            "apply",
            &[
                &cart,
                &Value::from("sylius_order_checkout"),
                &Value::from("select_payment"),
            ],
        )?;
        return Ok(cart);
    }
    Err(php::exception(
        r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodCannotBeChangedException",
        &[],
    )?)
}

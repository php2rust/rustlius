//! `PaymentMethodChanger`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Changer/PaymentMethodChanger.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Changer\PaymentMethodChanger";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Changer\PaymentMethodChangerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Core\Repository\PaymentRepositoryInterface",
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
        ])
        .property("private PaymentRepositoryInterface $paymentRepository")
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private ?PaymentMethodsResolverInterface $paymentMethodsResolver")
        .method(
            "__construct(\
                 PaymentRepositoryInterface $paymentRepository, \
                 PaymentMethodRepositoryInterface $paymentMethodRepository, \
                 ?PaymentMethodsResolverInterface $paymentMethodsResolver = null)",
            constructor,
        )
        .method(
            "changePaymentMethod(\
                 string $paymentMethodCode, mixed $paymentId, OrderInterface $order): \
                 OrderInterface",
            change_payment_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRepository", args[0].clone())?;
    this.set("paymentMethodRepository", args[1].clone())?;
    this.set("paymentMethodsResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `changePaymentMethod()`.
fn change_payment_method(this: &Value, args: &[Value]) -> Outcome {
    let payment_method_code = &args[0];
    let payment_id = &args[1];
    let order = &args[2];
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
        &[payment_id, &order.call("getId", &[])?],
    )?;
    assert::not_null(&[
        &payment,
        &Value::from("Can not find payment with given identifier."),
    ])?;
    if !this.get("paymentMethodsResolver")?.is_null()
        && !php::in_array(&[
            &payment_method,
            &this
                .get("paymentMethodsResolver")?
                .call("getSupportedMethods", &[&payment])?,
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodCannotBeChangedException",
            &[],
        )?);
    }
    if same(&order.call("getState", &[])?, &Value::from("new")) {
        assert::same(&[
            &payment.call("getState", &[])?,
            &Value::from("new"),
            &Value::from("Can not change payment method for this payment"),
        ])?;
        payment.call("setMethod", &[&payment_method])?;
        return Ok(order.clone());
    }
    Err(php::exception(
        r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodCannotBeChangedException",
        &[],
    )?)
}

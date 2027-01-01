//! `OrderPaymentProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Provider/OrderPaymentProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Payment\Provider\OrderPaymentProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Payment\Provider\OrderPaymentProviderInterface"])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
            r"Sylius\Component\Core\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Factory\PaymentFactoryInterface",
            r"Sylius\Component\Payment\Resolver\DefaultPaymentMethodResolverInterface",
        ])
        .property("private DefaultPaymentMethodResolverInterface $defaultPaymentMethodResolver")
        .property("private PaymentFactoryInterface $paymentFactory")
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 DefaultPaymentMethodResolverInterface $defaultPaymentMethodResolver, \
                 PaymentFactoryInterface $paymentFactory, StateMachineInterface $stateMachine)",
            constructor,
        )
        .method(
            "provideOrderPayment(OrderInterface $order, string $targetState): PaymentInterface",
            provide_order_payment,
        )
        .method(
            "private getLastPayment(OrderInterface $order): ?PaymentInterface",
            get_last_payment,
        )
        .method(
            "private getDefaultPaymentMethod(\
                 PaymentInterface $payment, OrderInterface $order): ?PaymentMethodInterface",
            get_default_payment_method,
        )
        .method(
            "private applyRequiredTransition(\
                 PaymentInterface $payment, string $targetState): void",
            apply_required_transition,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultPaymentMethodResolver", args[0].clone())?;
    this.set("paymentFactory", args[1].clone())?;
    this.set("stateMachine", args[2].clone())?;
    Ok(Value::Null)
}

/// `provideOrderPayment()`.
fn provide_order_payment(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let target_state = &args[1];
    let payment = this.get("paymentFactory")?.call(
        "createWithAmountAndCurrencyCode",
        &[
            &order.call("getTotal", &[])?,
            &order.call("getCurrencyCode", &[])?,
        ],
    )?;
    let mut payment_method = this.call("getDefaultPaymentMethod", &[&payment, order])?;
    let last_payment = this.call("getLastPayment", &[order])?;
    if !last_payment.is_null() {
        payment_method = last_payment.call("getMethod", &[])?;
    }
    if payment_method.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Core\Payment\Exception\NotProvidedOrderPaymentException",
            &[],
        )?);
    }
    payment.call("setMethod", &[&payment_method])?;
    this.call("applyRequiredTransition", &[&payment, target_state])?;
    Ok(payment)
}

/// `getLastPayment()`.
fn get_last_payment(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let last_cancelled_payment = order.call("getLastPayment", &[&Value::from("cancelled")])?;
    if !last_cancelled_payment.is_null() {
        return Ok(last_cancelled_payment);
    }
    order.call("getLastPayment", &[&Value::from("failed")])
}

/// `getDefaultPaymentMethod()`.
fn get_default_payment_method(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let order = &args[1];
    match php::attempt(|| {
        payment.call("setOrder", &[order])?;
        let payment_method = this
            .get("defaultPaymentMethodResolver")?
            .call("getDefaultPaymentMethod", &[payment])?;
        assert::is_instance_of(&[
            &payment_method,
            &Value::from(r"Sylius\Component\Core\Model\PaymentMethodInterface"),
        ])?;
        Ok(payment_method)
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Payment\Exception\UnresolvedDefaultPaymentMethodException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `applyRequiredTransition()`.
fn apply_required_transition(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let target_state = &args[1];
    if same(target_state, &payment.call("getState", &[])?) {
        return Ok(Value::Null);
    }
    let target_transition = this.get("stateMachine")?.call(
        "getTransitionToState",
        &[payment, &Value::from("sylius_payment"), target_state],
    )?;
    if !target_transition.is_null() {
        this.get("stateMachine")?.call(
            "apply",
            &[payment, &Value::from("sylius_payment"), &target_transition],
        )?;
    }
    Ok(Value::Null)
}

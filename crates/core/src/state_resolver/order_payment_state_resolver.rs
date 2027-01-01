//! `OrderPaymentStateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/StateResolver/OrderPaymentStateResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\StateResolver\OrderPaymentStateResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\StateResolver\StateResolverInterface"])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private StateMachineInterface $stateMachine")
        .method(
            "__construct(StateMachineInterface $stateMachine)",
            constructor,
        )
        .method("resolve(OrderInterface $order): void", resolve)
        .method(
            "private getTargetTransition(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): ?string",
            get_target_transition,
        )
        .method(
            "private getPaymentsWithState(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order, string $state): \
                 Collection",
            get_payments_with_state,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    let target_transition = this.call("getTargetTransition", &[order])?;
    if !target_transition.is_null() {
        if this
            .get("stateMachine")?
            .call(
                "can",
                &[
                    order,
                    &Value::from("sylius_order_payment"),
                    &target_transition,
                ],
            )?
            .is_truthy()
        {
            this.get("stateMachine")?.call(
                "apply",
                &[
                    order,
                    &Value::from("sylius_order_payment"),
                    &target_transition,
                ],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `getTargetTransition()`.
fn get_target_transition(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let mut refunded_payment_total = Value::from(0);
    let refunded_payments =
        this.call("getPaymentsWithState", &[order, &Value::from("refunded")])?;
    for (_, payment) in refunded_payments.pairs()? {
        refunded_payment_total =
            ops::add(&refunded_payment_total, &payment.call("getAmount", &[])?)?;
    }
    if ops::less(&Value::from(0), &refunded_payments.call("count", &[])?)
        && !ops::less(&refunded_payment_total, &order.call("getTotal", &[])?)
    {
        return Ok("refund".into());
    }
    if ops::less(&refunded_payment_total, &order.call("getTotal", &[])?)
        && ops::less(&Value::from(0), &refunded_payment_total)
    {
        return Ok("partially_refund".into());
    }
    let mut completed_payment_total = Value::from(0);
    let completed_payments =
        this.call("getPaymentsWithState", &[order, &Value::from("completed")])?;
    for (_, payment) in completed_payments.pairs()? {
        completed_payment_total =
            ops::add(&completed_payment_total, &payment.call("getAmount", &[])?)?;
    }
    if (ops::less(&Value::from(0), &completed_payments.call("count", &[])?)
        && !ops::less(&completed_payment_total, &order.call("getTotal", &[])?))
        || order
            .call("getPayments", &[])?
            .call("isEmpty", &[])?
            .is_truthy()
    {
        return Ok("pay".into());
    }
    if ops::less(&completed_payment_total, &order.call("getTotal", &[])?)
        && ops::less(&Value::from(0), &completed_payment_total)
    {
        return Ok("partially_pay".into());
    }
    let mut authorized_payment_total = Value::from(0);
    let authorized_payments =
        this.call("getPaymentsWithState", &[order, &Value::from("authorized")])?;
    for (_, payment) in authorized_payments.pairs()? {
        authorized_payment_total =
            ops::add(&authorized_payment_total, &payment.call("getAmount", &[])?)?;
    }
    if ops::less(&Value::from(0), &authorized_payments.call("count", &[])?)
        && !ops::less(&authorized_payment_total, &order.call("getTotal", &[])?)
    {
        return Ok("authorize".into());
    }
    if ops::less(&authorized_payment_total, &order.call("getTotal", &[])?)
        && ops::less(&Value::from(0), &authorized_payment_total)
    {
        return Ok("partially_authorize".into());
    }
    let mut processing_payment_total = Value::from(0);
    let processing_payments =
        this.call("getPaymentsWithState", &[order, &Value::from("processing")])?;
    for (_, payment) in processing_payments.pairs()? {
        processing_payment_total =
            ops::add(&processing_payment_total, &payment.call("getAmount", &[])?)?;
    }
    if ops::less(&Value::from(0), &processing_payments.call("count", &[])?)
        && !ops::less(&processing_payment_total, &order.call("getTotal", &[])?)
    {
        return Ok("request_payment".into());
    }
    let has_replayable_payment = Value::from(
        !this
            .call("getPaymentsWithState", &[order, &Value::from("cart")])?
            .call("isEmpty", &[])?
            .is_truthy()
            || !this
                .call("getPaymentsWithState", &[order, &Value::from("new")])?
                .call("isEmpty", &[])?
                .is_truthy(),
    );
    if has_replayable_payment.is_truthy() {
        return Ok("request_payment".into());
    }
    Ok(Value::Null)
}

/// `getPaymentsWithState()`.
fn get_payments_with_state(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let state = &args[1];
    let payments = order.call("getPayments", &[])?.call(
        "filter",
        &[&{
            let state = state.clone();
            php::closure(move |args| {
                let payment = &args[0];
                Ok(Value::from(same(&state, &payment.call("getState", &[])?)))
            })
        }],
    )?;
    assert::all_is_instance_of(&[
        &payments,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    Ok(payments)
}

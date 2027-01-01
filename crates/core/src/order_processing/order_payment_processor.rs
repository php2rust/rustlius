//! `OrderPaymentProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderPaymentProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderPaymentProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .uses(crate::payment::claimed_by_gateway_checker::claimed_by_gateway_checker)
        .import(&[
            r"Sylius\Component\Core\Payment\Provider\OrderPaymentProviderInterface",
            r"Sylius\Component\Core\Payment\Remover\OrderPaymentsRemoverInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private OrderPaymentProviderInterface $orderPaymentProvider")
        .property("private OrderPaymentsRemoverInterface $orderPaymentsRemover")
        .property("private array $unprocessableOrderStates")
        .property("private string $targetState")
        .method(
            "__construct(\
                 OrderPaymentProviderInterface $orderPaymentProvider, \
                 OrderPaymentsRemoverInterface $orderPaymentsRemover, array \
                 $unprocessableOrderStates, string $targetState = 'cart')",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .method(
            "private canPaymentsBeRemoved(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): bool",
            can_payments_be_removed,
        )
        .method(
            r"private removePayments(\Sylius\Component\Core\Model\OrderInterface $order): void",
            remove_payments,
        )
        .method(
            r"private cannotBeProcessed(\Sylius\Component\Core\Model\OrderInterface $order): bool",
            cannot_be_processed,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderPaymentProvider", args[0].clone())?;
    this.set("orderPaymentsRemover", args[1].clone())?;
    this.set("unprocessableOrderStates", args[2].clone())?;
    this.set("targetState", args[3].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if this.call("cannotBeProcessed", &[order])?.is_truthy() {
        return Ok(Value::Null);
    }
    if this.call("canPaymentsBeRemoved", &[order])?.is_truthy() {
        this.call("removePayments", &[order])?;
        return Ok(Value::Null);
    }
    let last_payment = order.call("getLastPayment", &[&this.get("targetState")?])?;
    if !last_payment.is_null() {
        if !this
            .call("isClaimedByGateway", &[&last_payment])?
            .is_truthy()
        {
            last_payment.call("setCurrencyCode", &[&order.call("getCurrencyCode", &[])?])?;
            last_payment.call("setAmount", &[&order.call("getTotal", &[])?])?;
            return Ok(Value::Null);
        }
        if same(
            &last_payment.call("getAmount", &[])?,
            &order.call("getTotal", &[])?,
        ) && same(
            &last_payment.call("getCurrencyCode", &[])?,
            &order.call("getCurrencyCode", &[])?,
        ) {
            return Ok(Value::Null);
        }
    }
    match php::attempt(|| {
        let new_payment = this
            .get("orderPaymentProvider")?
            .call("provideOrderPayment", &[order, &this.get("targetState")?])?;
        order.call("addPayment", &[&new_payment])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Core\Payment\Exception\NotProvidedOrderPaymentException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `canPaymentsBeRemoved()`.
fn can_payments_be_removed(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    this.get("orderPaymentsRemover")?
        .call("canRemovePayments", &[order])
}

/// `removePayments()`.
fn remove_payments(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    this.get("orderPaymentsRemover")?
        .call("removePayments", &[order])?;
    Ok(Value::Null)
}

/// `cannotBeProcessed()`.
fn cannot_be_processed(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    php::in_array(&[
        &order.call("getState", &[])?,
        &this.get("unprocessableOrderStates")?,
        &Value::from(true),
    ])
}

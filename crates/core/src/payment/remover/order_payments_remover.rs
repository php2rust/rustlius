//! `OrderPaymentsRemover`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Remover/OrderPaymentsRemover.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Payment\Remover\OrderPaymentsRemover";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Payment\Remover\OrderPaymentsRemoverInterface"])
        .uses(crate::payment::claimed_by_gateway_checker::claimed_by_gateway_checker)
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method(
            "canRemovePayments(OrderInterface $order): bool",
            can_remove_payments,
        )
        .method(
            "removePayments(OrderInterface $order): void",
            remove_payments,
        )
        .register();
}

/// `canRemovePayments()`.
fn can_remove_payments(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    Ok(Value::from(same(
        &Value::from(0),
        &order.call("getTotal", &[])?,
    )))
}

/// `removePayments()`.
fn remove_payments(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let removable_payments = order.call("getPayments", &[])?.call(
        "filter",
        &[&{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let payment = &args[0];
                Ok(Value::from(
                    same(&payment.call("getState", &[])?, &Value::from("cart"))
                        && !this.call("isClaimedByGateway", &[payment])?.is_truthy(),
                ))
            })
        }],
    )?;
    for (_, payment) in removable_payments.pairs()? {
        order.call("removePayment", &[&payment])?;
    }
    Ok(Value::Null)
}

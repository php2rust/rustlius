//! `PaymentToPayResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Resolver/PaymentToPayResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Resolver\PaymentToPayResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Resolver\PaymentToPayResolverInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
        ])
        .property("private string $state")
        .method("__construct(string $state)", constructor)
        .method(
            "getPayment(OrderInterface $order): ?PaymentInterface",
            get_payment,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("state", args[0].clone())?;
    Ok(Value::Null)
}

/// `getPayment()`.
fn get_payment(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    order.call("getLastPayment", &[&this.get("state")?])
}

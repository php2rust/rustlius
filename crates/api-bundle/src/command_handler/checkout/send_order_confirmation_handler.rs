//! `SendOrderConfirmationHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout/SendOrderConfirmationHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Checkout\SendOrderConfirmationHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Checkout\SendOrderConfirmation",
            r"Sylius\Bundle\CoreBundle\Mailer\OrderEmailManagerInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private OrderEmailManagerInterface $orderEmailManager")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, OrderEmailManagerInterface \
                 $orderEmailManager)",
            constructor,
        )
        .method(
            "__invoke(SendOrderConfirmation $sendOrderConfirmation): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("orderEmailManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let send_order_confirmation = &args[0];
    let order = this.get("orderRepository")?.call(
        "findOneByTokenValue",
        &[&send_order_confirmation.get("orderToken")?],
    )?;
    let email = order.call("getCustomer", &[])?.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("orderEmailManager")?
        .call("sendConfirmationEmail", &[&order])?;
    Ok(Value::Null)
}

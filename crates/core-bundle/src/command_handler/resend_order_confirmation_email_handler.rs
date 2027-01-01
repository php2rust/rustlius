//! `ResendOrderConfirmationEmailHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/ResendOrderConfirmationEmailHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CommandHandler\ResendOrderConfirmationEmailHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail",
            r"Sylius\Bundle\CoreBundle\Mailer\OrderEmailManagerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private OrderEmailManagerInterface $orderEmailManager")
        .property("private RepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 OrderEmailManagerInterface $orderEmailManager, RepositoryInterface \
                 $orderRepository)",
            constructor,
        )
        .method(
            "__invoke(ResendOrderConfirmationEmail $resendOrderConfirmation): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderEmailManager", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let resend_order_confirmation = &args[0];
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => resend_order_confirmation.get("orderTokenValue")?],
        )],
    )?;
    if order.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("The order with tokenValue %s has not been found"),
                &resend_order_confirmation.get("orderTokenValue")?,
            ])?],
        )?);
    }
    this.get("orderEmailManager")?
        .call("resendConfirmationEmail", &[&order])?;
    Ok(Value::Null)
}

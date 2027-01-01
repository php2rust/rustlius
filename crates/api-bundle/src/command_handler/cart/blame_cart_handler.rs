//! `BlameCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/BlameCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\BlameCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Cart\BlameCart",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(\
                 UserRepositoryInterface $shopUserRepository, OrderRepositoryInterface \
                 $orderRepository, OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method("__invoke(BlameCart $blameCart): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    this.set("orderProcessor", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let blame_cart = &args[0];
    let user = this
        .get("shopUserRepository")?
        .call("findOneByEmail", &[&blame_cart.get("shopUserEmail")?])?;
    if user.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from(
                "There is currently no customer with given email",
            )],
        )?);
    }
    let cart = this.get("orderRepository")?.call(
        "findCartByTokenValue",
        &[&blame_cart.get("orderTokenValue")?],
    )?;
    if cart.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\UnprocessableCartException",
            &[],
        )?);
    }
    if !cart.call("getCustomer", &[])?.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\ConflictHttpException",
            &[&Value::from("There is an assigned customer to this cart")],
        )?);
    }
    cart.call(
        "setCustomerWithAuthorization",
        &[&user.call("getCustomer", &[])?],
    )?;
    this.get("orderProcessor")?.call("process", &[&cart])?;
    Ok(Value::Null)
}

//! `OrderPayController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Controller/OrderPayController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Controller\OrderPayController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Order\Repository\OrderRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private OrderRepositoryInterface $orderRepository")
        .property("private iterable $payResponseProviders")
        .property("private iterable $afterPayResponseProviders")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, iterable $payResponseProviders, \
                 iterable $afterPayResponseProviders)",
            constructor,
        )
        .method(
            "payAction(Request $request, string $tokenValue): Response",
            pay_action,
        )
        .method(
            "afterPayAction(Request $request): Response",
            after_pay_action,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("payResponseProviders", args[1].clone())?;
    this.set("afterPayResponseProviders", args[2].clone())?;
    Ok(Value::Null)
}

/// `payAction()`.
fn pay_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token_value = &args[1];
    let order = this
        .get("orderRepository")?
        .call("findOneByTokenValue", &[token_value])?;
    if order.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("Order with token \"%s\" does not exist."),
                token_value,
            ])?],
        )?);
    }
    request.call("getSession", &[])?.call(
        "set",
        &[&Value::from("sylius_order_id"), &order.call("getId", &[])?],
    )?;
    for (_, provider) in this.get("payResponseProviders")?.pairs()? {
        if provider.call("supports", &[request, &order])?.is_truthy() {
            return provider.call("getResponse", &[request, &order]);
        }
    }
    Err(php::exception(
        "LogicException",
        &[&php::sprintf(&[
            &Value::from("No \"pay response provider\" available for order (id %s)."),
            &order.call("getId", &[])?,
        ])?],
    )?)
}

/// `afterPayAction()`.
fn after_pay_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    for (_, provider) in this.get("afterPayResponseProviders")?.pairs()? {
        if provider.call("supports", &[request])?.is_truthy() {
            return provider.call("getResponse", &[request]);
        }
    }
    Err(php::exception(
        "LogicException",
        &[&Value::from(
            "No \"after pay response provider\" available.",
        )],
    )?)
}

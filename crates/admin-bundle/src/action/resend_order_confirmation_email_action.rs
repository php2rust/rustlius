//! `ResendOrderConfirmationEmailAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/ResendOrderConfirmationEmailAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\ResendOrderConfirmationEmailAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendOrderConfirmationEmailDispatcherInterface", r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Repository\OrderRepositoryInterface", r"Symfony\Component\HttpFoundation\RedirectResponse", r"Symfony\Component\HttpFoundation\Request", r"Symfony\Component\HttpFoundation\RequestStack", r"Symfony\Component\HttpFoundation\Response", r"Symfony\Component\Routing\RouterInterface", r"Symfony\Component\Security\Csrf\CsrfTokenManagerInterface"])
.property("private OrderRepositoryInterface $orderRepository")
.property("private ResendOrderConfirmationEmailDispatcherInterface $resendOrderConfirmationEmailDispatcher")
.property("private ?CsrfTokenManagerInterface $csrfTokenManager")
.property("private RequestStack $requestStack")
.property("private RouterInterface $router")
.method("__construct(\
                 OrderRepositoryInterface $orderRepository, \
                 ResendOrderConfirmationEmailDispatcherInterface \
                 $resendOrderConfirmationEmailDispatcher, ?CsrfTokenManagerInterface \
                 $csrfTokenManager, RequestStack $requestStack, RouterInterface $router)", constructor)
.method("__invoke(Request $request): Response", invoke)
.method("private redirect(Request $request, OrderInterface $order): RedirectResponse", redirect)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("resendOrderConfirmationEmailDispatcher", args[1].clone())?;
    this.set("csrfTokenManager", args[2].clone())?;
    this.set("requestStack", args[3].clone())?;
    this.set("router", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let order_id = request
        .get("attributes")?
        .call("get", &[&Value::from("id"), &Value::from("")])?;
    if this.get("csrfTokenManager")?.is_truthy()
        && !this
            .get("csrfTokenManager")?
            .call(
                "isTokenValid",
                &[&construct(
                    r"Symfony\Component\Security\Csrf\CsrfToken",
                    &[
                        &order_id,
                        &php::strval(
                            &request
                                .get("query")?
                                .call("get", &[&Value::from("_csrf_token"), &Value::from("")])?,
                        )?,
                    ],
                )?],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    let order = this
        .get("orderRepository")?
        .call("findOrderById", &[&order_id])?;
    if order.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("The order with id %s has not been found"),
                &order_id,
            ])?],
        )?);
    }
    this.get("resendOrderConfirmationEmailDispatcher")?
        .call("dispatch", &[&order])?;
    call_static(
        r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
        "getFlashBag",
        &[&this.get("requestStack")?],
    )?
    .call(
        "add",
        &[
            &Value::from("success"),
            &Value::from("sylius.email.order_confirmation_resent"),
        ],
    )?;
    this.call("redirect", &[request, &order])
}

/// `redirect()`.
fn redirect(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let order = &args[1];
    let redirect = match request
        .get("attributes")?
        .call(
            "get",
            &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
        )?
        .item(&Value::from("redirect"))?
    {
        Value::Null => Value::Null,
        value => value,
    };
    if redirect.is_null() || php::is_array(&[&redirect])?.is_truthy() {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this.get("router")?.call(
                "generate",
                &[
                    &match redirect.item(&Value::from("route"))? {
                        Value::Null => "sylius_admin_order_show".into(),
                        value => value,
                    },
                    &match redirect.item(&Value::from("params"))? {
                        Value::Null => Value::from(php_array!["id" => order.call("getId", &[])?]),
                        value => value,
                    },
                ],
            )?],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call("generate", &[&redirect])?],
    )
}

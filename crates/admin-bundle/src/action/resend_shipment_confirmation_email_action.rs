//! `ResendShipmentConfirmationEmailAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/ResendShipmentConfirmationEmailAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\ResendShipmentConfirmationEmailAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResendShipmentConfirmationEmailDispatcherInterface", r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface", r"Symfony\Component\HttpFoundation\Request", r"Symfony\Component\HttpFoundation\RequestStack", r"Symfony\Component\HttpFoundation\Response", r"Symfony\Component\Security\Csrf\CsrfTokenManagerInterface"])
.property("private ShipmentRepositoryInterface $shipmentRepository")
.property("private ResendShipmentConfirmationEmailDispatcherInterface $resendShipmentConfirmationDispatcher")
.property("private ?CsrfTokenManagerInterface $csrfTokenManager")
.property("private RequestStack $requestStack")
.method("__construct(\
                 ShipmentRepositoryInterface $shipmentRepository, \
                 ResendShipmentConfirmationEmailDispatcherInterface \
                 $resendShipmentConfirmationDispatcher, ?CsrfTokenManagerInterface \
                 $csrfTokenManager, RequestStack $requestStack)", constructor)
.method("__invoke(Request $request): Response", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentRepository", args[0].clone())?;
    this.set("resendShipmentConfirmationDispatcher", args[1].clone())?;
    this.set("csrfTokenManager", args[2].clone())?;
    this.set("requestStack", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let shipment_id = request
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
                        &shipment_id,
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
    let shipment = this
        .get("shipmentRepository")?
        .call("find", &[&shipment_id])?;
    if shipment.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("The shipment with id %s has not been found"),
                &shipment_id,
            ])?],
        )?);
    }
    this.get("resendShipmentConfirmationDispatcher")?
        .call("dispatch", &[&shipment])?;
    call_static(
        r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
        "getFlashBag",
        &[&this.get("requestStack")?],
    )?
    .call(
        "add",
        &[
            &Value::from("success"),
            &Value::from("sylius.email.shipment_confirmation_resent"),
        ],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&request
            .get("headers")?
            .call("get", &[&Value::from("referer")])?],
    )
}
